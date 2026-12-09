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
use std::collections::BTreeSet;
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

fn fmt(_: &mut Session, a: &Args) -> Result<Value, String> {
    let mut targets: Vec<(String, PathBuf)> = Vec::new();
    match a.str("files") {
        Some(list) => targets.extend(list.split(';').map(str::trim).filter(|f| !f.is_empty()).map(|f| (f.to_string(), PathBuf::from(f)))),
        None => {
            let dir = folder(a.str("path"))?;
            targets.extend(inspect::read_folder(&dir)?.into_keys().map(|name| (name.clone(), dir.join(&name))));
        }
    }
    let (mut changed, mut failed) = (Vec::new(), Vec::new());
    for (name, path) in targets {
        let old = read(&path)?;
        match inspect::format(&old) {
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

/// The files changed in the git index (added, copied, modified, renamed) with their staged content,
/// and the removed ones, by path relative to `dir`.
fn staged(dir: &Path) -> Result<(Files, BTreeSet<String>), String> {
    let git = |args: &[&str]| -> Result<Vec<u8>, String> {
        let out = std::process::Command::new("git").arg("-C").arg(dir).args(args).output().map_err(|e| tr_fmt!("Cannot run git: {}", e))?;
        if out.status.success() {
            Ok(out.stdout)
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    };
    let names = |filter: &str| -> Result<Vec<String>, String> {
        let out = git(&["diff", "--cached", "--relative", "--name-only", "-z", filter])?;
        Ok(out.split(|b| *b == 0).filter(|n| !n.is_empty()).map(|n| String::from_utf8_lossy(n).into_owned()).collect())
    };
    let mut files = Files::new();
    for name in names("--diff-filter=ACMR")?.into_iter().filter(|n| inspect::is_project_file(n)) {
        files.insert(name.clone(), git(&["show", &format!(":./{name}")])?);
    }
    Ok((files, names("--diff-filter=D")?.into_iter().collect()))
}

fn check_files(_: &mut Session, a: &Args) -> Result<Value, String> {
    let dir = folder(a.str("path"))?;
    let mut files = inspect::read_folder(&dir)?;
    let mut only = None;
    if a.flag("staged") {
        let (changed, removed) = staged(&dir)?;
        files.retain(|name, _| !removed.contains(name));
        only = Some(changed.keys().cloned().collect::<BTreeSet<_>>());
        files.extend(changed);
    }
    let mut found = inspect::check(&files);
    if let Some(only) = only {
        found.retain(|f| only.contains(&f.file));
        let count = only.len();
        if found.is_empty() {
            return Ok(Value::String(tr_fmt!("{} staged files checked, no problems found", count)));
        }
    } else if found.is_empty() {
        return Ok(Value::String(tr_fmt!("{} files checked, no problems found", files.len())));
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
