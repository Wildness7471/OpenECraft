use super::*;
use crate::sample::demo_project;

/// The folder `plant` of a fresh test directory.
fn fresh(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openecraft-revisions-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("plant")
}

fn with_macro(name: &str, description: &str) -> Project {
    let mut prj = demo_project();
    prj.layout.macros.push(crate::panel::PanelMacro { name: name.into(), description: description.into(), ..Default::default() });
    prj
}

fn describe(folder: &ProjectFolder, name: &str, text: &str) {
    let mut prj = folder.load().unwrap().project;
    prj.layout.macros.iter_mut().find(|m| m.name == name).unwrap().description = text.into();
    folder.save(&prj).unwrap();
}

fn item(folder: &ProjectFolder, key: &str) -> ItemRevisions {
    folder.library_revisions().unwrap().into_iter().find(|i| i.kind == "macro" && i.key == key).unwrap()
}

fn description(folder: &ProjectFolder, name: &str) -> String {
    folder.load().unwrap().project.layout.macros.iter().find(|m| m.name == name).unwrap().description.clone()
}

#[test]
fn every_change_of_an_item_is_a_revision_with_the_hash_it_was_made_from() {
    let dir = fresh("chain");
    let folder = ProjectFolder::create(&dir, &with_macro("Row", "a")).unwrap();
    let first = item(&folder, "Row");
    assert_eq!(first.revisions.len(), 1);
    assert_eq!((first.revisions[0].previous.clone(), &first.revisions[0].hash), (None, &first.hash));
    describe(&folder, "Row", "b");
    describe(&folder, "Row", "b");
    let second = item(&folder, "Row");
    assert_ne!(second.hash, first.hash);
    assert_eq!(second.revisions.len(), 2, "a save without a change adds no revision");
    assert_eq!(second.revisions[1].previous.as_ref(), Some(&first.hash));
    assert_eq!(second.revisions[1].hash, second.hash);
    // The history is beside the item, never in its file.
    let file = std::fs::read_to_string(dir.join(&second.path)).unwrap();
    assert!(!file.contains(&second.hash));
    assert!(walk(&dir.join("history/library")).iter().any(|p| p.extension().is_some_and(|e| e == "jsonl")));
}

#[test]
fn a_sync_with_an_older_copy_leaves_the_newer_item_in_place() {
    let (newer_dir, older_dir) = (fresh("newer"), fresh("older"));
    let newer = ProjectFolder::create(&newer_dir, &with_macro("Row", "a")).unwrap();
    let older = ProjectFolder::create(&older_dir, &with_macro("Row", "a")).unwrap();
    describe(&newer, "Row", "b");
    let kept = item(&newer, "Row");
    let synced = newer.sync_library(&older_dir).unwrap();
    assert!(synced.added.is_empty() && synced.replaced.is_empty(), "{synced:?}");
    assert_eq!(synced.skipped.iter().map(|s| (s.kind.as_str(), s.key.as_str(), s.reason)).collect::<Vec<_>>(), [("macro", "Row", "older revision")]);
    assert_eq!(description(&newer, "Row"), "b");
    assert_eq!(item(&newer, "Row"), kept);
    // The other way round the newer copy is taken, with its revisions.
    let synced = older.sync_library(&newer_dir).unwrap();
    assert_eq!(synced.replaced, ["macro/Row"]);
    assert_eq!(description(&older, "Row"), "b");
    assert_eq!(item(&older, "Row").hash, kept.hash);
    assert!(item(&older, "Row").revisions.iter().any(|r| r.hash == kept.hash && r.previous.is_some()));
    // And a second sync changes nothing.
    assert_eq!(older.sync_library(&newer_dir).unwrap(), Synced::default());
}

#[test]
fn a_new_item_is_added_and_an_item_without_history_is_not_replaced() {
    let (mine_dir, other_dir) = (fresh("mine"), fresh("other"));
    let mine = ProjectFolder::create(&mine_dir, &with_macro("Row", "mine")).unwrap();
    let other = ProjectFolder::create(&other_dir, &with_macro("Row", "theirs")).unwrap();
    let mut prj = other.load().unwrap().project;
    prj.layout.macros.push(crate::panel::PanelMacro { name: "Extra".into(), ..Default::default() });
    other.save(&prj).unwrap();
    // An item from outside: no revisions of the item in place.
    std::fs::remove_dir_all(mine_dir.join("history")).unwrap();
    let synced = mine.sync_library(&other_dir).unwrap();
    assert_eq!(synced.added, ["macro/Extra"]);
    assert_eq!(synced.skipped.iter().map(|s| s.reason).collect::<Vec<_>>(), ["no history to tell which is newer"]);
    assert_eq!(description(&mine, "Row"), "mine");
    assert!(mine.load().unwrap().project.layout.macros.iter().any(|m| m.name == "Extra"));
}

fn history_lines(dir: &Path) -> usize {
    walk(&dir.join("history/library")).iter().map(|p| std::fs::read_to_string(p).unwrap().lines().count()).sum()
}

#[test]
fn a_file_another_program_changed_is_no_revision() {
    let dir = fresh("foreign");
    let folder = ProjectFolder::create(&dir, &with_macro("Row", "a")).unwrap();
    let mut prj = folder.load().unwrap().project;
    let path = dir.join(item(&folder, "Row").path);
    let pulled = std::fs::read_to_string(&path).unwrap().replace("\"a\"", "\"pulled\"");
    std::fs::write(&path, &pulled).unwrap();
    let lines = history_lines(&dir);
    prj.layout.macros[0].description = "mine".into();
    let saved = folder.save(&prj).unwrap();
    assert_eq!(saved.foreign, 1);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), pulled);
    assert_eq!(history_lines(&dir), lines, "nothing was written, so no revision");
}

#[test]
fn a_removed_item_is_not_brought_back_by_a_sync_with_an_old_copy() {
    let (mine_dir, other_dir) = (fresh("gone"), fresh("master"));
    let mine = ProjectFolder::create(&mine_dir, &with_macro("Row", "a")).unwrap();
    ProjectFolder::create(&other_dir, &with_macro("Row", "a")).unwrap();
    let mut prj = mine.load().unwrap().project;
    prj.layout.macros.clear();
    mine.save(&prj).unwrap();
    assert!(mine.library_revisions().unwrap().iter().all(|i| i.key != "Row"));
    let synced = mine.sync_library(&other_dir).unwrap();
    assert!(synced.added.is_empty(), "{synced:?}");
    assert_eq!(synced.skipped.iter().map(|s| s.reason).collect::<Vec<_>>(), ["removed here"]);
    assert!(mine.load().unwrap().project.layout.macros.is_empty());
}

#[test]
fn the_attributes_merge_history_files_by_union() {
    assert!(ATTRIBUTES.lines().any(|l| l == "history/**/*.jsonl merge=union"));
}
