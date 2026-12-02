//! The database of project folders (`openecraft_core::store::RowDb`): an application
//! calls [`register`] once, then every `ProjectFolder` keeps its rows in `project.oecdb`.
//! The stores stay open between calls (one writer thread each); a [`read`](RowDb::read)
//! opens the file again, so a change by another program is seen.
//! shortcut: one process writes a database at a time (no `.lock` yet, ADR 0008), so the open store is the truth between a read and the next one

use crate::SqliteStore;
use openecraft_core::storage::Files;
use openecraft_core::store::{set_database, Changeset, RowDb};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

struct FolderDb {
    open: Mutex<BTreeMap<PathBuf, SqliteStore>>,
}

static FOLDER_DB: FolderDb = FolderDb { open: Mutex::new(BTreeMap::new()) };

/// Makes project folders keep their rows in a database (native applications).
pub fn register() {
    set_database(&FOLDER_DB);
}

/// One name for a file however the caller spells its path.
fn key(path: &Path) -> PathBuf {
    match (path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")).canonicalize(), path.file_name()) {
        (Ok(dir), Some(name)) => dir.join(name),
        _ => path.to_path_buf(),
    }
}

/// What turns `old` into `new`.
fn diff(old: &Files, new: &Files) -> Changeset {
    let mut set = Changeset { removed: old.keys().filter(|p| !new.contains_key(*p)).cloned().collect(), ..Default::default() };
    for (path, content) in new.iter().filter(|(p, c)| old.get(*p) != Some(c)) {
        let part = if path.starts_with("pages/") {
            &mut set.pages
        } else if path.starts_with("files/") {
            &mut set.files
        } else {
            &mut set.records
        };
        part.insert(path.clone(), content.clone());
    }
    set
}

fn size(set: &Changeset) -> usize {
    set.pages.len() + set.records.len() + set.files.len() + set.removed.len()
}

impl FolderDb {
    fn with<T>(&self, db: &Path, run: impl FnOnce(&mut SqliteStore) -> Result<T, String>) -> Result<T, String> {
        let mut open = self.open.lock().map_err(|e| e.to_string())?;
        let key = key(db);
        if !open.contains_key(&key) {
            open.insert(key.clone(), SqliteStore::open(db)?);
        }
        run(open.get_mut(&key).expect("just opened"))
    }
}

impl RowDb for FolderDb {
    fn read(&self, db: &Path) -> Result<Files, String> {
        self.close(db);
        self.with(db, |store| Ok(store.rows().clone()))
    }

    fn replace(&self, db: &Path, rows: &Files) -> Result<usize, String> {
        self.with(db, |store| {
            let set = diff(store.rows(), rows);
            commit(store, &set)
        })
    }

    fn apply(&self, db: &Path, set: &Changeset) -> Result<usize, String> {
        self.with(db, |store| commit(store, set))
    }

    fn close(&self, db: &Path) {
        if let Ok(mut open) = self.open.lock() {
            open.remove(&key(db));
        }
    }
}

fn commit(store: &mut SqliteStore, set: &Changeset) -> Result<usize, String> {
    use openecraft_core::store::ProjectStore;
    if set.is_empty() {
        return Ok(0);
    }
    store.commit(set)?;
    store.flush()?;
    Ok(size(set))
}

#[cfg(test)]
mod tests;
