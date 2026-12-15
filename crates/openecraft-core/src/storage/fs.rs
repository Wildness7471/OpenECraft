//! The file system layer: the stores, the folder code and the archive code reach files only
//! through [`FileSystem`] (read, write, create exclusively, rename, list with size and time,
//! flush, lock). The local disk ([`Disk`], `std::fs`) is the default; [`Memory`] keeps
//! files in memory for tests. A file system is [`mount`]ed at a root path and serves every path
//! below it, so the stores keep taking plain paths. The browser, Android and iOS file systems
//! are later work; they implement the same trait.
//!
//! shortcut: a path is looked up in the mounts by its prefix as written, no normalising;
//! mounts are for tests and later platform file systems, one or two at a time.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::SystemTime;

/// Size and change time of a file or folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stat {
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

/// An entry of a folder listing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub path: PathBuf,
    pub stat: Stat,
}

/// A held lock; dropping it releases it.
pub struct Lock(#[allow(dead_code)] Box<dyn Send + Sync>);

/// The small file interface of a platform.
pub trait FileSystem: Send + Sync {
    fn read(&self, path: &Path) -> Result<Vec<u8>>;
    /// Writes the file whole, replacing one that exists; the folder must exist.
    fn write(&self, path: &Path, bytes: &[u8]) -> Result<()>;
    /// Writes a new file; fails with `AlreadyExists` when there is one.
    fn create_new(&self, path: &Path, bytes: &[u8]) -> Result<()>;
    /// Moves a file, replacing the target.
    fn rename(&self, from: &Path, to: &Path) -> Result<()>;
    fn remove_file(&self, path: &Path) -> Result<()>;
    /// Removes an empty folder.
    fn remove_dir(&self, path: &Path) -> Result<()>;
    fn create_dir_all(&self, path: &Path) -> Result<()>;
    fn stat(&self, path: &Path) -> Result<Stat>;
    /// The entries of a folder, in no fixed order.
    fn list(&self, dir: &Path) -> Result<Vec<Entry>>;
    /// Makes a file (or a folder, after renames in it) durable.
    fn flush(&self, path: &Path) -> Result<()>;
    /// Takes an exclusive lock on a file, which it creates; fails with `WouldBlock` when held.
    fn lock(&self, path: &Path) -> Result<Lock>;
    fn canonicalize(&self, path: &Path) -> Result<PathBuf>;
}

/// The local disk.
pub struct Disk;

fn stat_of(meta: &std::fs::Metadata) -> Stat {
    Stat { is_dir: meta.is_dir(), size: meta.len(), modified: meta.modified().ok() }
}

impl FileSystem for Disk {
    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        std::fs::read(path)
    }
    fn write(&self, path: &Path, bytes: &[u8]) -> Result<()> {
        std::fs::write(path, bytes)
    }
    fn create_new(&self, path: &Path, bytes: &[u8]) -> Result<()> {
        use std::io::Write;
        std::fs::OpenOptions::new().write(true).create_new(true).open(path)?.write_all(bytes)
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        std::fs::rename(from, to)
    }
    fn remove_file(&self, path: &Path) -> Result<()> {
        std::fs::remove_file(path)
    }
    fn remove_dir(&self, path: &Path) -> Result<()> {
        std::fs::remove_dir(path)
    }
    fn create_dir_all(&self, path: &Path) -> Result<()> {
        std::fs::create_dir_all(path)
    }
    fn stat(&self, path: &Path) -> Result<Stat> {
        std::fs::metadata(path).map(|m| stat_of(&m))
    }
    fn list(&self, dir: &Path) -> Result<Vec<Entry>> {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            // follow a link to a folder; a broken link is listed as the link itself. Only a link costs a
            // call of its own: the size and time of any other entry come with the listing.
            let meta = match entry.file_type() {
                Ok(kind) if !kind.is_symlink() => entry.metadata()?,
                _ => std::fs::metadata(entry.path()).or_else(|_| entry.metadata())?,
            };
            out.push(Entry { path: entry.path(), stat: stat_of(&meta) });
        }
        Ok(out)
    }
    fn flush(&self, path: &Path) -> Result<()> {
        // Windows syncs only a handle opened for writing and cannot open a folder: its renames are durable without
        match std::fs::OpenOptions::new().write(true).open(path) {
            // only a folder may refuse to sync; a file must not hide a failed write
            Ok(file) => match file.sync_all() {
                Err(_) if path.is_dir() => Ok(()),
                r => r,
            },
            // a folder opens only for reading; syncing it makes renames durable where the system allows it
            Err(_) if path.is_dir() => {
                let _ = std::fs::File::open(path).and_then(|dir| dir.sync_all());
                Ok(())
            }
            Err(e) => Err(e),
        }
    }
    fn lock(&self, path: &Path) -> Result<Lock> {
        let file = std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(path)?;
        file.try_lock().map_err(|e| match e {
            std::fs::TryLockError::WouldBlock => Error::from(ErrorKind::WouldBlock),
            std::fs::TryLockError::Error(e) => e,
        })?;
        Ok(Lock(Box::new(file)))
    }
    fn canonicalize(&self, path: &Path) -> Result<PathBuf> {
        std::fs::canonicalize(path)
    }
}

#[derive(Default)]
struct Files {
    files: BTreeMap<PathBuf, (Vec<u8>, SystemTime)>,
    dirs: BTreeSet<PathBuf>,
    locked: BTreeSet<PathBuf>,
}

/// Files in memory, for tests and for platforms without a disk.
#[derive(Default)]
pub struct Memory(Arc<Mutex<Files>>);

struct Held(Arc<Mutex<Files>>, PathBuf);

impl Drop for Held {
    fn drop(&mut self) {
        if let Ok(mut all) = self.0.lock() {
            all.locked.remove(&self.1);
        }
    }
}

fn not_found() -> Error {
    Error::from(ErrorKind::NotFound)
}

impl Memory {
    pub fn new() -> Memory {
        Memory::default()
    }
    fn all(&self) -> std::sync::MutexGuard<'_, Files> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Files {
    fn put(&mut self, path: &Path, bytes: &[u8]) -> Result<()> {
        if self.dirs.contains(path) {
            return Err(Error::from(ErrorKind::IsADirectory));
        }
        if !path.parent().is_some_and(|p| self.dirs.contains(p)) {
            return Err(not_found());
        }
        self.files.insert(path.to_path_buf(), (bytes.to_vec(), SystemTime::now()));
        Ok(())
    }
}

impl FileSystem for Memory {
    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        self.all().files.get(path).map(|(bytes, _)| bytes.clone()).ok_or_else(not_found)
    }
    fn write(&self, path: &Path, bytes: &[u8]) -> Result<()> {
        self.all().put(path, bytes)
    }
    fn create_new(&self, path: &Path, bytes: &[u8]) -> Result<()> {
        let mut all = self.all();
        if all.files.contains_key(path) || all.dirs.contains(path) {
            return Err(Error::from(ErrorKind::AlreadyExists));
        }
        all.put(path, bytes)
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        let mut all = self.all();
        if !to.parent().is_some_and(|p| all.dirs.contains(p)) || all.dirs.contains(to) {
            return Err(not_found());
        }
        let file = all.files.remove(from).ok_or_else(not_found)?;
        all.files.insert(to.to_path_buf(), file);
        Ok(())
    }
    fn remove_file(&self, path: &Path) -> Result<()> {
        self.all().files.remove(path).map(|_| ()).ok_or_else(not_found)
    }
    fn remove_dir(&self, path: &Path) -> Result<()> {
        let mut all = self.all();
        if !all.dirs.contains(path) {
            return Err(not_found());
        }
        if all.files.keys().chain(all.dirs.iter()).any(|p| p.parent() == Some(path)) {
            return Err(Error::from(ErrorKind::DirectoryNotEmpty));
        }
        all.dirs.remove(path);
        Ok(())
    }
    fn create_dir_all(&self, path: &Path) -> Result<()> {
        let mut all = self.all();
        if all.files.contains_key(path) {
            return Err(Error::from(ErrorKind::AlreadyExists));
        }
        all.dirs.extend(path.ancestors().filter(|p| !p.as_os_str().is_empty()).map(Path::to_path_buf));
        Ok(())
    }
    fn stat(&self, path: &Path) -> Result<Stat> {
        let all = self.all();
        match all.files.get(path) {
            Some((bytes, time)) => Ok(Stat { is_dir: false, size: bytes.len() as u64, modified: Some(*time) }),
            None if all.dirs.contains(path) => Ok(Stat { is_dir: true, size: 0, modified: None }),
            None => Err(not_found()),
        }
    }
    fn list(&self, dir: &Path) -> Result<Vec<Entry>> {
        let all = self.all();
        if !all.dirs.contains(dir) {
            return Err(not_found());
        }
        let files = all.files.iter().filter(|(p, _)| p.parent() == Some(dir)).map(|(p, (bytes, time))| Entry { path: p.clone(), stat: Stat { is_dir: false, size: bytes.len() as u64, modified: Some(*time) } });
        let dirs = all.dirs.iter().filter(|p| p.parent() == Some(dir)).map(|p| Entry { path: p.clone(), stat: Stat { is_dir: true, size: 0, modified: None } });
        Ok(files.chain(dirs).collect())
    }
    fn flush(&self, path: &Path) -> Result<()> {
        self.stat(path).map(|_| ())
    }
    fn lock(&self, path: &Path) -> Result<Lock> {
        let mut all = self.all();
        if all.locked.contains(path) {
            return Err(Error::from(ErrorKind::WouldBlock));
        }
        if !all.files.contains_key(path) {
            all.put(path, &[])?;
        }
        all.locked.insert(path.to_path_buf());
        Ok(Lock(Box::new(Held(self.0.clone(), path.to_path_buf()))))
    }
    fn canonicalize(&self, path: &Path) -> Result<PathBuf> {
        self.stat(path).map(|_| path.to_path_buf())
    }
}

static MOUNTS: RwLock<Vec<(PathBuf, Arc<dyn FileSystem>)>> = RwLock::new(Vec::new());

/// A file system mounted at a root; unmounted when dropped.
pub struct Mount(PathBuf);

impl Drop for Mount {
    fn drop(&mut self) {
        if let Ok(mut all) = MOUNTS.write() {
            all.retain(|(root, _)| *root != self.0);
        }
    }
}

/// Serves every path below `root` from `fs`, the root itself a folder.
pub fn mount(root: &Path, fs: Arc<dyn FileSystem>) -> Mount {
    let _ = fs.create_dir_all(root);
    if let Ok(mut all) = MOUNTS.write() {
        all.retain(|(r, _)| r != root);
        all.push((root.to_path_buf(), fs));
    }
    Mount(root.to_path_buf())
}

fn at(path: &Path) -> Arc<dyn FileSystem> {
    let all = MOUNTS.read().unwrap_or_else(|e| e.into_inner());
    all.iter().filter(|(root, _)| path.starts_with(root)).max_by_key(|(root, _)| root.components().count()).map_or_else(|| Arc::new(Disk) as Arc<dyn FileSystem>, |(_, fs)| fs.clone())
}

pub fn read(path: impl AsRef<Path>) -> Result<Vec<u8>> {
    let path = path.as_ref();
    at(path).read(path)
}
pub fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> Result<()> {
    let path = path.as_ref();
    at(path).write(path, bytes.as_ref())
}
pub fn create_new(path: impl AsRef<Path>, bytes: &[u8]) -> Result<()> {
    let path = path.as_ref();
    at(path).create_new(path, bytes)
}
pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<()> {
    let from = from.as_ref();
    at(from).rename(from, to.as_ref())
}
pub fn remove_file(path: impl AsRef<Path>) -> Result<()> {
    let path = path.as_ref();
    at(path).remove_file(path)
}
pub fn remove_dir(path: impl AsRef<Path>) -> Result<()> {
    let path = path.as_ref();
    at(path).remove_dir(path)
}
pub fn create_dir_all(path: impl AsRef<Path>) -> Result<()> {
    let path = path.as_ref();
    at(path).create_dir_all(path)
}
pub fn stat(path: impl AsRef<Path>) -> Result<Stat> {
    let path = path.as_ref();
    at(path).stat(path)
}
pub fn list(dir: impl AsRef<Path>) -> Result<Vec<Entry>> {
    let dir = dir.as_ref();
    at(dir).list(dir)
}
pub fn flush(path: impl AsRef<Path>) -> Result<()> {
    let path = path.as_ref();
    at(path).flush(path)
}
pub fn lock(path: impl AsRef<Path>) -> Result<Lock> {
    let path = path.as_ref();
    at(path).lock(path)
}
pub fn canonicalize(path: impl AsRef<Path>) -> Result<PathBuf> {
    let path = path.as_ref();
    at(path).canonicalize(path)
}
pub fn exists(path: impl AsRef<Path>) -> bool {
    stat(path).is_ok()
}
pub fn is_file(path: impl AsRef<Path>) -> bool {
    stat(path).is_ok_and(|s| !s.is_dir)
}
pub fn is_dir(path: impl AsRef<Path>) -> bool {
    stat(path).is_ok_and(|s| s.is_dir)
}
/// Whether a folder holds nothing, or does not exist.
pub fn is_empty(dir: impl AsRef<Path>) -> bool {
    list(dir).map_or(true, |entries| entries.is_empty())
}
/// Copies a file; returns its size.
pub fn copy(from: impl AsRef<Path>, to: impl AsRef<Path>) -> Result<u64> {
    let bytes = read(from)?;
    write(to, &bytes)?;
    Ok(bytes.len() as u64)
}

#[cfg(test)]
mod tests;
