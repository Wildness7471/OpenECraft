//! File tools of a split project folder (plan 3.25a): `fmt`, `check_files`, `show_file` and
//! `find_device`. They read the files of the folder (`openecraft_core::storage::fs`), not the open
//! project; the work is in `openecraft_core::storage::inspect`.

use super::{optional, param, Args, Kind, Tool};
use crate::session::Session;
use openecraft_core::storage::fs;
use openecraft_core::storage::inspect::{self, Finding};
use openecraft_core::storage::Files;
use openecraft_i18n::{io_error, tr, tr_const, tr_fmt};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub static TOOLS: &[Tool] = &[
    Tool {
        name: "fmt",
        help: tr_const!("Rewrites the files of a project folder into their canonical form (key order, one property per line, ids as client.counter) without changing their meaning"),
        params: &[
            optional("path", Kind::Str, tr_const!("Project folder (default: the folder with project.json at or above the current folder)")),
            optional("files", Kind::Str, tr_const!("Only these files, separated by ';'")),
            optional("dry_run", Kind::Bool, tr_const!("Write nothing; fail if a file is not canonical")),
        ],
        needs_project: false,
        run: fmt,
    },
    Tool {
        name: "check_files",
        help: tr_const!("Checks the files of a project folder: files that do not parse, malformed or duplicate ids, references to missing objects, client numbers without a client file, records in the wrong file; the result is file:line: message, and the command fails if there is a problem"),
        params: &[
            optional("path", Kind::Str, tr_const!("Project folder (default: the folder with project.json at or above the current folder)")),
            optional("staged", Kind::Bool, tr_const!("Check the files of the git index (what the next commit holds), for a pre-commit hook")),
        ],
        needs_project: false,
        run: check_files,
    },
    Tool {
        name: "show_file",
        help: tr_const!("Prints a project file with every id followed by the name of the object it refers to"),
        params: &[
            param("file", Kind::Str, tr_const!("The file, such as pages/105.json or data/cables/0.128-143.json")),
            optional("path", Kind::Str, tr_const!("Project folder (default: the folder with project.json at or above the file)")),
        ],
        needs_project: false,
        run: show_file,
    },
    Tool {
        name: "find_device",
        help: tr_const!("Finds a device by its full tag, such as =PLANT+CAB1-K1: prints the file and line of its record and of its symbols, with the ids resolved"),
        params: &[
            param("tag", Kind::Str, tr_const!("Full tag of the device")),
            optional("path", Kind::Str, tr_const!("Project folder (default: the folder with project.json at or above the current folder)")),
        ],
        needs_project: false,
        run: find_device,
    },
];

fn folder(path: Option<&str>) -> Result<PathBuf, String> {
    inspect::project_dir(Path::new(path.unwrap_or(".")))
}

fn lines(found: &[Finding]) -> String {
    found.iter().map(Finding::text).collect::<Vec<_>>().join("\n")
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| tr_fmt!("Cannot read {}: {}", path.display(), io_error(&e)))
}

/// The name of a file in its project folder (`pages/1.json`); the path as given if it is in none.
fn project_name(path: &Path) -> String {
    let Ok(dir) = inspect::project_dir(path) else { return path.display().to_string() };
    let full = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    full.strip_prefix(&dir).map_or_else(|_| path.display().to_string(), |rel| rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"))
}

fn fmt(_: &mut Session, a: &Args) -> Result<Value, String> {
    let mut targets: Vec<(String, PathBuf)> = Vec::new();
    match a.str("files") {
        Some(list) => {
            let base = a.str("path").map(|p| folder(Some(p))).transpose()?;
            for f in list.split(';').map(str::trim).filter(|f| !f.is_empty()) {
                let path = match &base {
                    Some(dir) if Path::new(f).is_relative() => dir.join(f),
                    _ => PathBuf::from(f),
                };
                targets.push((project_name(&path), path));
            }
        }
        None => {
            let dir = folder(a.str("path"))?;
            // The client files are written by the working copy in their own compact form.
            let names = inspect::read_folder(&dir)?.into_keys().filter(|name| !name.starts_with("data/clients/"));
            targets.extend(names.map(|name| (name.clone(), dir.join(&name))));
        }
    }
    let (mut changed, mut failed) = (Vec::new(), Vec::new());
    for (name, path) in targets {
        let old = read(&path)?;
        match inspect::format(&name, &old) {
            Ok(new) if new == old => {}
            Ok(new) => {
                if !a.flag("dry_run") {
                    let temp = PathBuf::from(format!("{}.tmp", path.display()));
                    fs::write(&temp, &new).and_then(|()| fs::rename(&temp, &path)).map_err(|e| tr_fmt!("Cannot write {}: {}", path.display(), io_error(&e)))?;
                }
                changed.push(name);
            }
            Err(e) => failed.push(format!("{name}: {e}")),
        }
    }
    if !failed.is_empty() {
        return Err(failed.join("\n"));
    }
    if a.flag("dry_run") && !changed.is_empty() {
        return Err(changed.iter().map(|f| tr_fmt!("{} is not canonical", f)).collect::<Vec<_>>().join("\n"));
    }
    Ok(Value::String(if changed.is_empty() { tr("All files are canonical").to_string() } else { changed.iter().map(|f| tr_fmt!("Rewrote {}", f)).collect::<Vec<_>>().join("\n") }))
}

/// Runs git in `dir` with `input` on its standard input.
fn git(dir: &Path, args: &[&str], input: Vec<u8>) -> Result<Vec<u8>, String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| tr_fmt!("Cannot run git: {}", e))?;
    let mut stdin = child.stdin.take().ok_or_else(|| tr_fmt!("Cannot run git: {}", "stdin"))?;
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let out = child.wait_with_output().map_err(|e| tr_fmt!("Cannot run git: {}", e))?;
    let _ = writer.join();
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// The project files of the whole git index, which is what the next commit holds, by path relative to
/// `dir`: two git processes, whatever the number of files.
fn staged(dir: &Path) -> Result<Files, String> {
    let bad = || tr_fmt!("Cannot read {}: {}", dir.display(), "git");
    let listing = git(dir, &["ls-files", "-s", "-z"], Vec::new())?;
    let mut entries = Vec::new();
    for entry in listing.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let text = String::from_utf8_lossy(entry);
        let (meta, name) = text.split_once('\t').ok_or_else(bad)?;
        let meta: Vec<&str> = meta.split(' ').collect();
        if meta.len() == 3 && meta[0] != "160000" && inspect::is_project_file(name) {
            entries.push((name.to_string(), meta[1].to_string()));
        }
    }
    let wanted: String = entries.iter().map(|(_, sha)| format!("{sha}\n")).collect();
    let blobs = git(dir, &["cat-file", "--batch"], wanted.into_bytes())?;
    let (mut files, mut at) = (Files::new(), 0);
    for (name, _) in entries {
        let end = blobs[at..].iter().position(|b| *b == b'\n').ok_or_else(bad)? + at;
        let size: usize = String::from_utf8_lossy(&blobs[at..end]).split(' ').nth(2).and_then(|n| n.parse().ok()).ok_or_else(bad)?;
        files.insert(name, blobs.get(end + 1..end + 1 + size).ok_or_else(bad)?.to_vec());
        at = end + size + 2;
    }
    Ok(files)
}

fn check_files(_: &mut Session, a: &Args) -> Result<Value, String> {
    let dir = folder(a.str("path"))?;
    let only_staged = a.flag("staged");
    let files = if only_staged { staged(&dir)? } else { inspect::read_folder(&dir)? };
    let found = inspect::check(&files);
    if found.is_empty() {
        let count = files.len();
        return Ok(Value::String(if only_staged { tr_fmt!("{} staged files checked, no problems found", count) } else { tr_fmt!("{} files checked, no problems found", count) }));
    }
    Err(lines(&found))
}

fn show_file(_: &mut Session, a: &Args) -> Result<Value, String> {
    let file = a.req("file");
    let dir = folder(Some(a.str("path").unwrap_or(file)))?;
    let target = if fs::is_file(file) { fs::canonicalize(file).map_err(|e| tr_fmt!("Cannot read {}: {}", file, io_error(&e)))? } else { dir.join(file) };
    let name = target.strip_prefix(&dir).map_err(|_| tr_fmt!("{} is not in the project folder {}", file, dir.display()))?.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/");
    Ok(Value::String(inspect::show(&inspect::read_folder(&dir)?, &name)?))
}

fn find_device(_: &mut Session, a: &Args) -> Result<Value, String> {
    let (tag, dir) = (a.req("tag"), folder(a.str("path"))?);
    let hits = inspect::find_device(&inspect::read_folder(&dir)?, tag);
    if hits.is_empty() {
        return Err(tr_fmt!("No device {} in the files of {}", tag, dir.display()));
    }
    let shown: Vec<String> = hits.iter().map(|h| format!("{}:{}\n{}", h.file, h.line, h.record.lines().map(|l| format!("  {l}")).collect::<Vec<_>>().join("\n"))).collect();
    Ok(Value::String(shown.join("\n")))
}

#[cfg(test)]
mod tests;
