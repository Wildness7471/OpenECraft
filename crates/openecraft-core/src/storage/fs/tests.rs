use super::*;
use std::io::ErrorKind::{AlreadyExists, DirectoryNotEmpty, NotFound, WouldBlock};

fn kind<T>(result: Result<T>) -> ErrorKind {
    result.err().expect("an error").kind()
}

/// What every file system does the same way, below `root`.
fn conforms(fs: &dyn FileSystem, root: &Path) {
    fs.create_dir_all(&root.join("a/b")).unwrap();
    assert!(fs.stat(&root.join("a")).unwrap().is_dir);
    let file = root.join("a/one.json");
    assert_eq!(kind(fs.read(&file)), NotFound);
    assert_eq!(kind(fs.write(&root.join("none/x"), b"x")), NotFound, "the folder must exist");
    fs.write(&file, b"{}").unwrap();
    fs.write(&file, b"{ }").unwrap();
    assert_eq!(fs.read(&file).unwrap(), b"{ }");
    let stat = fs.stat(&file).unwrap();
    assert!(!stat.is_dir && stat.size == 3 && stat.modified.is_some());
    assert_eq!(kind(fs.create_new(&file, b"x")), AlreadyExists);
    fs.create_new(&root.join("a/two.json"), b"2").unwrap();
    fs.rename(&file, &root.join("a/b/moved.json")).unwrap();
    assert_eq!(kind(fs.read(&file)), NotFound);
    fs.rename(&root.join("a/two.json"), &root.join("a/b/moved.json")).unwrap();
    assert_eq!(fs.read(&root.join("a/b/moved.json")).unwrap(), b"2", "a rename replaces the target");
    let mut listed = fs.list(&root.join("a")).unwrap();
    listed.sort_by(|x, y| x.path.cmp(&y.path));
    assert_eq!(listed.len(), 1);
    assert!(listed[0].path == root.join("a/b") && listed[0].stat.is_dir);
    let inner = fs.list(&root.join("a/b")).unwrap();
    assert!(inner.len() == 1 && inner[0].stat.size == 1 && !inner[0].stat.is_dir);
    assert_eq!(kind(fs.list(&root.join("a/none"))), NotFound);
    assert_eq!(kind(fs.remove_dir(&root.join("a/b"))), DirectoryNotEmpty);
    fs.flush(&root.join("a/b/moved.json")).unwrap();
    fs.flush(&root.join("a/b")).unwrap();
    let lock = fs.lock(&root.join("a/.lock")).unwrap();
    assert_eq!(kind(fs.lock(&root.join("a/.lock"))), WouldBlock);
    drop(lock);
    drop(fs.lock(&root.join("a/.lock")).unwrap());
    fs.remove_file(&root.join("a/b/moved.json")).unwrap();
    assert_eq!(kind(fs.remove_file(&root.join("a/b/moved.json"))), NotFound);
    fs.remove_dir(&root.join("a/b")).unwrap();
    assert_eq!(kind(fs.stat(&root.join("a/b"))), NotFound);
}

#[test]
fn the_disk_conforms() {
    let root = std::env::temp_dir().join(format!("openecraft-fs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    conforms(&Disk, &root);
    let _ = std::fs::remove_dir_all(&root);
}

/// A link to a folder is listed as a folder, as `Path::is_dir` sees it.
#[cfg(unix)]
#[test]
fn the_disk_follows_a_link_to_a_folder() {
    let root = std::env::temp_dir().join(format!("openecraft-fs-link-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("real")).unwrap();
    std::os::unix::fs::symlink(root.join("real"), root.join("link")).unwrap();
    std::os::unix::fs::symlink(root.join("gone"), root.join("broken")).unwrap();
    let listed = Disk.list(&root).unwrap();
    let is_dir = |n: &str| listed.iter().find(|e| e.path == root.join(n)).map(|e| e.stat.is_dir);
    assert_eq!((is_dir("link"), is_dir("real"), is_dir("broken")), (Some(true), Some(true), Some(false)));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_memory_file_system_conforms() {
    conforms(&Memory::new(), Path::new("/memory-conformance"));
}

#[test]
fn a_mounted_file_system_serves_the_paths_below_its_root() {
    let root = PathBuf::from("/memory-mounted");
    let mount = mount(&root, Arc::new(Memory::new()));
    write(root.join("x.txt"), "hi").unwrap();
    assert_eq!(read(root.join("x.txt")).unwrap(), b"hi");
    assert!(is_file(root.join("x.txt")) && is_dir(&root) && !is_empty(&root));
    assert_eq!(copy(root.join("x.txt"), root.join("y.txt")).unwrap(), 2);
    drop(mount);
    assert!(!exists(root.join("x.txt")), "unmounted, the paths are the disk's again");
}
