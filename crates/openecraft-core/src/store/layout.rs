//! The project folder: `Name.oecproj` (JSON: name, format, project ID, standards)
//! next to `project.json` (the index of the split format), `pages/`, `data/`,
//! `documents/` (the embedded files by their hash, `storage::EMBEDDED` under another
//! name), `models/`, `.gitattributes` and `.gitignore`. A save writes what differs,
//! every file through a temporary file and a rename. Old project files (`.oec`,
//! `.oecp`, `.oecz`) become a folder with [`ProjectFolder::import`].
//! A save writes and removes only files that still hold what the project read from
//! them: what another program changed meanwhile (a pull) is kept and counted
//! ([`Saved::foreign`]).
//! shortcut: no journal over several files and no `.lock`, the database store (PR 3, 5, 6) takes over the crash safety

use super::split_folder::{self, Saved};
use super::{Changeset, Loaded};
use crate::archive::{self, Conversion};
use crate::model::Project;
use crate::storage::{self, Files, EMBEDDED, FILE_REF};
use openecraft_i18n::{io_error, tr_fmt};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const EXT: &str = "oecproj";
const DOCUMENTS: &str = "documents";
const MODELS: &str = "models";
/// The index of the split format on disk.
const INDEX_FILE: &str = "project.json";
const ATTRIBUTES: &str = "# OpenECraft project folder: no conversion of line ends, merged record by record\n# (git config merge.openecraft.driver, see docs/command-line.md).\n*.oecproj -text\nproject.json -text merge=openecraft\npages/*.json -text merge=openecraft\ndata/**/*.json -text merge=openecraft\ndocuments/** binary\nmodels/** binary\n";
const IGNORE: &str = "# OpenECraft: lock and files of a save in progress\n.lock\n*.tmp\n";

/// Hashes of the files of a folder as they were when its project was read or last
/// saved, by path in the folder (`documents/` files by their name: no hash).
type Seen = BTreeMap<String, String>;

/// `Seen` of every opened manifest. A front end opens the folder again for every
/// save, so the files read must outlive a `ProjectFolder`.
static SEEN: Mutex<BTreeMap<PathBuf, Seen>> = Mutex::new(BTreeMap::new());

/// The content of `Name.oecproj`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Manifest {
    pub name: String,
    /// File format of the project (`Project::format`).
    pub format: u32,
    /// Version of the file layout (`storage::LAYOUT`).
    pub layout: u32,
    /// Identifies the project through copies and renames.
    pub id: String,
    /// The standards of the project in the order of their precedence.
    pub standards: Vec<String>,
}

/// The path names the manifest of a project folder.
pub fn is_manifest(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case(EXT))
}

/// Where a project folder saved as `chosen` goes: there, if the folder is empty or holds
/// a project folder already, otherwise into a new folder named like the file.
pub fn place(chosen: &Path) -> PathBuf {
    let mut manifest = chosen.to_path_buf();
    if !is_manifest(chosen) {
        manifest.as_mut_os_string().push(format!(".{EXT}"));
    }
    let dir = folder_of(&manifest);
    let free = manifest.is_file() || std::fs::read_dir(dir).map_or(true, |mut entries| entries.next().is_none());
    match (free, manifest.file_stem(), manifest.file_name()) {
        (false, Some(stem), Some(name)) => dir.join(stem).join(name),
        _ => manifest,
    }
}

/// Keeps the original of a folder that opening converted: a copy of the whole folder as
/// `<folder>.format<N>.bak` beside it (an earlier backup stays). Returns the copy, or
/// none when nothing was converted.
pub fn backup_original(manifest: &Path, conv: &Conversion) -> Result<Option<PathBuf>, String> {
    if !conv.converted() {
        return Ok(None);
    }
    let dir = folder_of(manifest).canonicalize().map_err(|e| cannot_read(manifest, &e))?;
    let mut name = dir.file_name().unwrap_or_default().to_owned();
    name.push(format!(".format{}.bak", conv.from));
    let backup = dir.with_file_name(name);
    if !backup.exists() {
        copy_dir(&dir, &backup)?;
    }
    Ok(Some(backup))
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    make_dir(to)?;
    for entry in std::fs::read_dir(from).map_err(|e| cannot_read(from, &e))?.flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target).map_err(|e| cannot_write(&target, &e))?;
        }
    }
    Ok(())
}

/// An open project folder.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectFolder {
    manifest_path: PathBuf,
    pub manifest: Manifest,
}

impl ProjectFolder {
    /// Writes `prj` into the new or empty folder `dir` and opens it; the manifest is
    /// named after the project.
    pub fn create(dir: &Path, prj: &Project) -> Result<ProjectFolder, String> {
        ProjectFolder::create_at(&dir.join(format!("{}.{EXT}", file_stem(&prj.info.name))), prj)
    }

    /// Like [`ProjectFolder::create`] with the manifest as given; the folder is its parent.
    pub fn create_at(manifest_path: &Path, prj: &Project) -> Result<ProjectFolder, String> {
        let dir = folder_of(manifest_path);
        if std::fs::read_dir(dir).is_ok_and(|mut entries| entries.next().is_some()) {
            return Err(tr_fmt!("The folder {} is not empty: a project folder needs a folder of its own", dir.display()));
        }
        make_dir(dir)?;
        let manifest = Manifest { id: new_id(dir, &prj.info.name), standards: vec!["general".into()], ..Default::default() };
        let folder = ProjectFolder { manifest_path: manifest_path.to_path_buf(), manifest };
        folder.save(prj)?;
        ProjectFolder::open(manifest_path)
    }

    /// Opens the folder of a manifest.
    pub fn open(manifest: &Path) -> Result<ProjectFolder, String> {
        let bytes = std::fs::read(manifest).map_err(|e| cannot_read(manifest, &e))?;
        let data: Manifest = serde_json::from_slice(&bytes).map_err(|e| tr_fmt!("Not a valid project file: {}", e))?;
        if data.layout > storage::LAYOUT {
            return Err(tr_fmt!("The project was written by a newer version (file layout {})", data.layout));
        }
        Ok(ProjectFolder { manifest_path: manifest.to_path_buf(), manifest: data })
    }

    fn dir(&self) -> &Path {
        folder_of(&self.manifest_path)
    }

    /// The project of the folder; the files it was read from are remembered for
    /// [`ProjectFolder::save`]. Of `documents/` only the files the project names are read.
    pub fn load(&self) -> Result<Loaded, String> {
        let dir = self.dir();
        let (mut files, mut seen) = (Files::new(), Seen::new());
        let index = dir.join(INDEX_FILE);
        let content = std::fs::read(&index).map_err(|e| cannot_read(&index, &e))?;
        seen.insert(INDEX_FILE.into(), storage::sha256(&content));
        files.insert(storage::INDEX.to_string(), content);
        for top in ["pages", "data"] {
            for path in walk(&dir.join(top)) {
                let rel = rel_path(dir, &path);
                let content = std::fs::read(&path).map_err(|e| cannot_read(&path, &e))?;
                seen.insert(rel.clone(), storage::sha256(&content));
                files.insert(rel, content);
            }
        }
        let named = format!("\"{FILE_REF}{EMBEDDED}");
        let mut wanted = BTreeSet::new();
        for content in files.values() {
            let Ok(text) = std::str::from_utf8(content) else { continue };
            for (at, _) in text.match_indices(&named) {
                let name = text[at + named.len()..].split('"').next().unwrap_or_default();
                if !name.is_empty() && !name.contains(['/', '\\']) {
                    wanted.insert(name.to_string());
                }
            }
        }
        for name in wanted {
            // A missing file is reported by the reader (`storage::join`).
            if let Ok(content) = std::fs::read(dir.join(DOCUMENTS).join(&name)) {
                seen.insert(format!("{DOCUMENTS}/{name}"), String::new());
                files.insert(format!("{EMBEDDED}{name}"), content);
            }
        }
        remember(&self.manifest_path, seen);
        storage::join(&files).map(|(project, conversion)| Loaded { project, conversion })
    }

    /// Makes the folder hold `prj`. A file another program changed since the project
    /// was read stays as it is (counted in `foreign`): the project lacks its changes
    /// until it is read again.
    pub fn save(&self, prj: &Project) -> Result<Saved, String> {
        let mut prj = prj.clone();
        prj.sync_device_ids();
        prj.format = prj.file_format();
        let files = storage::split(&prj)?;
        let dir = self.dir();
        make_dir(&dir.join(MODELS))?;
        // shortcut: a folder this process did not read is taken as it is now, so a save over it keeps nothing of others
        let mut seen = SEEN.lock().ok().and_then(|all| all.get(&self.manifest_path).cloned()).unwrap_or_else(|| hash_disk(dir));
        let mut saved = Saved::default();
        // The index last: it names the files that belong to the project.
        let rest = files.iter().filter(|(name, _)| *name != storage::INDEX);
        for (name, content) in rest.chain(files.get_key_value(storage::INDEX)) {
            write_file(dir, name, content, &mut seen, &mut saved)?;
        }
        // Pages and records the project dropped, and embedded files it replaced: only
        // those it read itself; the others came from elsewhere.
        for top in ["pages", "data", DOCUMENTS] {
            for path in walk(&dir.join(top)) {
                let rel = rel_path(dir, &path);
                let named = if top == DOCUMENTS { format!("{EMBEDDED}{}", &rel[DOCUMENTS.len() + 1..]) } else { rel.clone() };
                if (top == DOCUMENTS || rel.ends_with(".json")) && !files.contains_key(&named) {
                    let known = match seen.get(&rel) {
                        Some(h) if top == DOCUMENTS => h.is_empty(),
                        Some(h) => std::fs::read(&path).is_ok_and(|old| *h == storage::sha256(&old)),
                        None => false,
                    };
                    if known && std::fs::remove_file(&path).is_ok() {
                        seen.remove(&rel);
                        saved.changed += 1;
                    } else if !known && top != DOCUMENTS {
                        saved.foreign += 1;
                    }
                }
            }
        }
        for (name, content) in [(".gitattributes", ATTRIBUTES), (".gitignore", IGNORE)] {
            if !dir.join(name).exists() {
                write_atomic(&dir.join(name), content.as_bytes())?;
            }
        }
        // The ID and the standards may have been changed on disk meanwhile.
        let base = ProjectFolder::open(&self.manifest_path).map_or_else(|_| self.manifest.clone(), |f| f.manifest);
        let manifest = Manifest { name: prj.info.name.clone(), format: prj.format, layout: storage::LAYOUT, ..base };
        let json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())? + "\n";
        if std::fs::read(&self.manifest_path).map_or(true, |old| old != json.as_bytes()) {
            write_atomic(&self.manifest_path, json.as_bytes())?;
            saved.changed += 1;
        }
        remember(&self.manifest_path, seen);
        Ok(saved)
    }

    /// Applies the changes of one operation: only the files of the changeset are written
    /// (the index last) and removed, with the rules of [`ProjectFolder::save`]: what
    /// another program changed is kept and counted. The manifest stays as it is until a
    /// full save. Needs the project read through [`ProjectFolder::load`] in this process
    /// (otherwise the files are taken as they are now).
    pub fn commit(&self, changes: &Changeset) -> Result<Saved, String> {
        let dir = self.dir();
        let mut seen = SEEN.lock().ok().and_then(|all| all.get(&self.manifest_path).cloned()).unwrap_or_else(|| hash_disk(dir));
        let mut saved = Saved::default();
        let all = [&changes.pages, &changes.records, &changes.files];
        let named = all.iter().flat_map(|set| set.iter()).filter(|(name, _)| *name != storage::INDEX);
        for (name, content) in named.chain(changes.records.get_key_value(storage::INDEX)) {
            write_file(dir, name, content, &mut seen, &mut saved)?;
        }
        for name in &changes.removed {
            let rel = disk_name(name);
            let path = dir.join(&rel);
            let known = match (seen.get(&rel), std::fs::read(&path)) {
                (Some(h), Ok(old)) => *h == storage::sha256(&old),
                _ => false,
            };
            if known && std::fs::remove_file(&path).is_ok() {
                seen.remove(&rel);
                saved.changed += 1;
            } else if path.is_file() {
                saved.foreign += 1;
            }
        }
        remember(&self.manifest_path, seen);
        Ok(saved)
    }

    /// Turns a project file (`.oec`), an archive (`.oecz`) or a split project (`.oecp`
    /// index) into the new project folder `dir`. The original stays; when opening it
    /// converted it, a backup of it is made beside it (`archive::backup_original`).
    /// Returns the folder, what was converted and the backup.
    pub fn import(source: &Path, dir: &Path) -> Result<(ProjectFolder, Conversion, Option<PathBuf>), String> {
        let (prj, conv, backup) = if split_folder::is_index(source) {
            let (prj, conv) = split_folder::open(source)?;
            (prj, conv, None)
        } else {
            let bytes = std::fs::read(source).map_err(|e| cannot_read(source, &e))?;
            let (prj, conv) = archive::read_project(&bytes)?;
            let backup = archive::backup_original(source, &bytes, &conv)?;
            (prj, conv, backup)
        };
        Ok((ProjectFolder::create(dir, &prj)?, conv, backup))
    }

    /// Writes the project as a project file (`.oec`), the exchange and git format.
    pub fn export(&self, file: &Path) -> Result<(), String> {
        let json = self.load()?.project.to_json();
        std::fs::write(file, json).map_err(|e| tr_fmt!("Cannot write {}: {}", file.display(), io_error(&e)))
    }
}

/// Writes one file of the split format into the folder unless it holds the content
/// already; a file another program changed since it was read is kept and counted.
fn write_file(dir: &Path, name: &str, content: &[u8], seen: &mut Seen, saved: &mut Saved) -> Result<(), String> {
    let rel = disk_name(name);
    let path = dir.join(&rel);
    if name.starts_with(EMBEDDED) {
        // Named by their content.
        if !path.is_file() {
            write_atomic(&path, content)?;
            saved.changed += 1;
        }
        seen.insert(rel, String::new());
        return Ok(());
    }
    let new = storage::sha256(content);
    match std::fs::read(&path) {
        Ok(old) if old == content => {}
        Ok(old) if seen.get(&rel) != Some(&storage::sha256(&old)) => {
            saved.foreign += 1;
            return Ok(());
        }
        _ => {
            write_atomic(&path, content)?;
            saved.changed += 1;
        }
    }
    seen.insert(rel, new);
    Ok(())
}

/// `files/<hash>.<ext>` is `documents/<hash>.<ext>` on disk, the index is `project.json`.
fn disk_name(name: &str) -> String {
    if name == storage::INDEX {
        INDEX_FILE.into()
    } else if let Some(file) = name.strip_prefix(EMBEDDED) {
        format!("{DOCUMENTS}/{file}")
    } else {
        name.into()
    }
}

fn rel_path(dir: &Path, path: &Path) -> String {
    path.strip_prefix(dir).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default()
}

fn folder_of(manifest: &Path) -> &Path {
    match manifest.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    }
}

fn remember(manifest: &Path, seen: Seen) {
    if let Ok(mut all) = SEEN.lock() {
        all.insert(manifest.to_path_buf(), seen);
    }
}

/// The files of the folder as they are now.
fn hash_disk(dir: &Path) -> Seen {
    let mut seen = Seen::new();
    for top in ["pages", "data", DOCUMENTS] {
        for path in walk(&dir.join(top)) {
            let hash = if top == DOCUMENTS { String::new() } else { std::fs::read(&path).map(|c| storage::sha256(&c)).unwrap_or_default() };
            seen.insert(rel_path(dir, &path), hash);
        }
    }
    if let Ok(content) = std::fs::read(dir.join(INDEX_FILE)) {
        seen.insert(INDEX_FILE.into(), storage::sha256(&content));
    }
    seen
}

/// All files below `dir`, without the temporary files of a save.
fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(walk(&path));
        } else if path.extension().is_none_or(|e| e != "tmp") {
            found.push(path);
        }
    }
    found.sort();
    found
}

fn write_atomic(path: &Path, content: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        make_dir(parent)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, content).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| cannot_write(path, &e))
}

fn make_dir(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| cannot_write(dir, &e))
}

fn cannot_read(path: &Path, e: &std::io::Error) -> String {
    tr_fmt!("Cannot read {}: {}", path.display(), io_error(e))
}

fn cannot_write(path: &Path, e: &std::io::Error) -> String {
    tr_fmt!("Cannot write {}: {}", path.display(), io_error(e))
}

/// The name of the manifest: the project name without characters a file name cannot hold.
fn file_stem(name: &str) -> String {
    let stem: String = name.chars().map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') { c } else { '_' }).collect();
    let stem = stem.trim().trim_matches('.');
    if stem.is_empty() {
        "project".into()
    } else {
        stem.into()
    }
}

/// shortcut: derived from name, folder and time, not unique across machines; the ID of 2.1 / 3.18 replaces it
fn new_id(dir: &Path, name: &str) -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    storage::sha256(format!("{name}|{}|{nanos}|{}", dir.display(), std::process::id()).as_bytes())[..32].to_string()
}

#[cfg(test)]
mod tests;
