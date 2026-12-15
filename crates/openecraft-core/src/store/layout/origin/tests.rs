use super::*;
use crate::sample::demo_project;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openecraft-origin-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A project folder `a` in `root` and its manifest.
fn project(root: &Path) -> PathBuf {
    let folder = ProjectFolder::create(&root.join("a"), &demo_project()).unwrap();
    folder.manifest_path.clone()
}

fn manifest_of(dir: &Path) -> PathBuf {
    std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).find(|p| is_manifest(p)).unwrap()
}

fn id_of(manifest: &Path) -> String {
    ProjectFolder::open(manifest).unwrap().manifest.id
}

#[test]
fn save_as_new_gives_a_new_project_id() {
    let root = temp_dir("save-as-new");
    let a = project(&root);
    let (prj, before) = (ProjectFolder::open(&a).unwrap().load().unwrap().project, id_of(&a));
    let b = ProjectFolder::create(&root.join("b"), &prj).unwrap();
    assert_ne!(b.manifest.id, before);
    assert_eq!(id_of(&a), before, "the original keeps its ID");
    // A folder that holds a project is not written over: no second project with its ID.
    assert!(ProjectFolder::create(&root.join("b"), &prj).is_err());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_folder_copied_by_hand_is_found_and_offered_a_new_id() {
    let root = temp_dir("hand-copy");
    let a = project(&root);
    assert_eq!(recognize(&a), Origin::Here);
    copy_dir(a.parent().unwrap(), &root.join("copy")).unwrap();
    let b = manifest_of(&root.join("copy"));
    assert_eq!(id_of(&a), id_of(&b));
    let original = fs::canonicalize(a.parent().unwrap()).unwrap();
    // Found at every open until answered; nothing is changed by finding it.
    assert_eq!(recognize(&b), Origin::Copy { from: original.clone() });
    assert_eq!(recognize(&b), Origin::Copy { from: original });
    assert_eq!(id_of(&a), id_of(&b));
    let new = renew_id(&b).unwrap();
    assert_eq!(id_of(&b), new);
    assert_ne!(new, id_of(&a));
    assert_eq!(recognize(&b), Origin::Here);
    assert_eq!(recognize(&a), Origin::Here);
    // The folder still loads and saves with its new ID.
    let folder = ProjectFolder::open(&b).unwrap();
    let prj = folder.load().unwrap().project;
    folder.save(&prj).unwrap();
    assert_eq!(id_of(&b), new);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_copy_can_keep_the_shared_id() {
    let root = temp_dir("keep");
    let a = project(&root);
    copy_dir(a.parent().unwrap(), &root.join("copy")).unwrap();
    let b = manifest_of(&root.join("copy"));
    assert!(matches!(recognize(&b), Origin::Copy { .. }));
    keep_here(&b);
    assert_eq!(recognize(&b), Origin::Here);
    assert_eq!(id_of(&a), id_of(&b));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_clone_is_not_a_copy() {
    let root = temp_dir("clone");
    let a = project(&root);
    // A clone has the files of git, not the ignored `.session/` of the original.
    copy_dir(a.parent().unwrap(), &root.join("clone")).unwrap();
    std::fs::remove_dir_all(root.join("clone").join(SESSION)).unwrap();
    let b = manifest_of(&root.join("clone"));
    assert_eq!(recognize(&b), Origin::Here);
    assert_eq!(id_of(&a), id_of(&b), "the shared ID stays");
    assert!(root.join("clone").join(SESSION).join(PLACE).is_file());
    assert_eq!(recognize(&b), Origin::Here);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_moved_folder_is_not_a_copy() {
    let root = temp_dir("moved");
    let a = project(&root);
    assert_eq!(recognize(&a), Origin::Here);
    std::fs::rename(a.parent().unwrap(), root.join("moved")).unwrap();
    assert_eq!(recognize(&manifest_of(&root.join("moved"))), Origin::Here);
    let _ = std::fs::remove_dir_all(root);
}
