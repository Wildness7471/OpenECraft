use super::*;
use crate::sample::{demo_project, EXAMPLES};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openecraft-store-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn changes_between_match_the_split_files() {
    let old = demo_project();
    let mut new = old.clone();
    new.pages[0].name.push_str(" (edited)");
    let all = Changeset::between(None, &old).unwrap();
    assert!(all.removed.is_empty());
    let mut files = Files::new();
    for set in [&all.pages, &all.records, &all.files] {
        files.extend(set.clone());
    }
    assert!(files == storage::split(&old).unwrap());
    let (changed, _) = storage::split_since(&new, Some(&old)).unwrap();
    let set = Changeset::between(Some(&old), &new).unwrap();
    let mut got = set.pages.clone();
    got.extend(set.records.clone());
    got.extend(set.files.clone());
    assert!(got == changed);
    assert!(set.pages.len() == 1 && set.removed.is_empty());
}

#[test]
fn example_projects_commit_and_reload() {
    for example in EXAMPLES {
        let prj = (example.build)();
        let mut store = MemoryStore::default();
        store.commit(&Changeset::between(None, &prj).unwrap()).unwrap();
        assert!(store.load().unwrap().project == prj, "{}", prj.info.name);
    }
}

#[test]
fn a_failed_folder_commit_leaves_the_store_as_it_was() {
    let dir = temp_dir("failed");
    let prj = demo_project();
    let mut store = FolderStore::create(&dir.join("plant.oecp"), &prj).unwrap();
    let before = store.meta();
    // A file where a folder of the format is needed.
    std::fs::remove_dir_all(dir.join("pages")).unwrap();
    std::fs::write(dir.join("pages"), b"in the way").unwrap();
    let mut new = prj.clone();
    new.pages[0].name.push_str(" (edited)");
    assert!(store.commit(&Changeset::between(Some(&prj), &new).unwrap()).is_err());
    assert_eq!(store.meta(), before);
    assert!(store.load().unwrap().project == prj);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_store_conforms() {
    let dir = temp_dir("all");
    let demo = demo_project();
    conformance::suite(&demo, |prj| MemoryStore::new(prj).unwrap(), |store| store);
    let (split, count) = (dir.join("split"), std::cell::Cell::new(0));
    let path = |n: usize| split.join(n.to_string()).join("plant.oecp");
    conformance::suite(
        &demo,
        |prj| {
            count.set(count.get() + 1);
            FolderStore::create(&path(count.get()), prj).unwrap()
        },
        |_| FolderStore::open(&path(count.get())).unwrap(),
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_folder_store_conforms_on_a_memory_file_system() {
    let root = PathBuf::from("/memory-store-folder");
    let _mount = storage::fs::mount(&root, std::sync::Arc::new(storage::fs::Memory::new()));
    let (demo, count) = (demo_project(), std::cell::Cell::new(0));
    let path = |n: usize| root.join(n.to_string()).join("plant.oecp");
    conformance::suite(
        &demo,
        |prj| {
            count.set(count.get() + 1);
            FolderStore::create(&path(count.get()), prj).unwrap()
        },
        |_| FolderStore::open(&path(count.get())).unwrap(),
    );
    assert!(!std::fs::exists(&root).unwrap_or(false), "nothing reached the disk");
}

#[test]
fn a_folder_with_a_file_per_cable_is_regrouped_by_its_first_commit() {
    let mut prj = demo_project();
    for i in 0..5u64 {
        let id = prj.new_id();
        prj.cables.push(crate::model::Cable { id, tag: format!("W{i}"), ..Default::default() });
    }
    // The files of an earlier version: one bare record per cable.
    let mut files = storage::split(&prj).unwrap();
    files.retain(|path, _| !path.starts_with("data/cables/"));
    for cable in &prj.cables {
        files.insert(storage::group::legacy_paths("cables", [cable.id]).next().unwrap(), serde_json::to_vec(cable).unwrap());
    }
    let mut store = MemoryStore(Core { files, ..Default::default() });
    let old = store.load().unwrap().project;
    assert!(old == prj);
    assert!(store.pages_stale(&old).unwrap());
    // Nothing changed, yet the first commit writes the groups and removes the old files.
    store.save(&old).unwrap();
    assert!(storage::legacy_paths(&old).iter().all(|path| store.read_file(path).unwrap().is_none()));
    assert!(store.0.files.keys().any(|path| path.starts_with("data/cables/0.")));
    assert!(store.load().unwrap().project == prj);
    assert!(!store.pages_stale(&old).unwrap());
    assert_eq!(store.0.files, storage::split(&prj).unwrap());
}

#[test]
fn a_record_back_in_the_band_does_not_leave_a_stale_own_file() {
    let dir = temp_dir("band");
    let mut prj = demo_project();
    let id = prj.new_id();
    prj.cables.push(crate::model::Cable { id, tag: "x".repeat(70 * 1024), ..Default::default() });
    let mut store = ProjectFolderStore::create(&dir.join("plant.oecp"), &prj).unwrap();
    let own = storage::group::own_path("data/cables", id);
    assert!(dir.join(&own).is_file());
    // Shrinks into the hysteresis band: the file of its own stays.
    prj.cables.last_mut().unwrap().tag = "x".repeat(50 * 1024);
    store.save(&prj).unwrap();
    assert!(dir.join(&own).is_file());
    // The session commit does not know the own file; it must still remove it.
    let mut new = prj.clone();
    new.cables.last_mut().unwrap().tag = "edited".into();
    store.commit(&Changeset::between(Some(&prj), &new).unwrap()).unwrap();
    assert!(!dir.join(&own).exists());
    assert!(store.load().unwrap().project == new);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_folder_with_a_file_per_part_in_the_older_layout_is_rewritten_by_its_first_commit() {
    let prj = demo_project();
    // The files of an earlier version: one bare record per part in 16 folders, named by stem, and their order.
    let mut files = storage::split(&prj).unwrap();
    files.retain(|path, _| !path.starts_with("data/parts/"));
    let stems: Vec<String> = prj.parts.iter().map(|p| storage::file_stem(&p.number)).collect();
    for (part, stem) in prj.parts.iter().zip(&stems) {
        files.insert(storage::record_path("data/parts", stem, true), serde_json::to_vec(part).unwrap());
    }
    files.insert("data/parts/order.json".into(), serde_json::to_vec(&stems).unwrap());
    let mut store = MemoryStore(Core { files, ..Default::default() });
    let old = store.load().unwrap().project;
    assert!(old == prj);
    assert!(store.pages_stale(&old).unwrap());
    // Nothing changed, yet the first commit writes a file per part and removes the old files.
    store.save(&old).unwrap();
    assert!(stems.iter().all(|stem| store.read_file(&storage::record_path("data/parts", stem, true)).unwrap().is_none()));
    assert!(prj.parts.iter().all(|p| store.read_file(&storage::parts::path(&p.number)).unwrap().is_some()));
    assert!(store.load().unwrap().project == prj);
    assert!(!store.pages_stale(&old).unwrap());
    assert_eq!(store.0.files, storage::split(&prj).unwrap());
}
