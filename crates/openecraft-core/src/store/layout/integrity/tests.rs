use super::*;
use crate::sample::demo_project;

fn folder(name: &str) -> (PathBuf, ProjectFolder) {
    let dir = std::env::temp_dir().join(format!("openecraft-integrity-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let prj = demo_project();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    (dir.join(format!("{}.{EXT}", file_stem(&prj.info.name))), folder)
}

const DAY: u64 = 86_400;
const NOW: u64 = 1_800_000_000 / DAY * DAY;

#[test]
fn conflict_markers_are_named_with_file_and_line_and_refuse_the_load() {
    let (manifest, folder) = folder("markers");
    let dir = folder_of(&manifest);
    let page = walk(&dir.join("pages")).remove(0);
    let text = std::fs::read_to_string(&page).unwrap();
    std::fs::write(&page, format!("{{\n<<<<<<< HEAD\n{text}=======\n>>>>>>> other\n")).unwrap();
    let err = folder.load().err().unwrap();
    let name = rel_path(dir, &page);
    assert!(err.contains(&format!("{name}, line 2")), "{err}");
}

#[test]
fn conflict_markers_in_the_index_are_named() {
    let (manifest, folder) = folder("index");
    let index = folder_of(&manifest).join(INDEX_FILE);
    let text = std::fs::read_to_string(&index).unwrap();
    std::fs::write(&index, format!("<<<<<<< HEAD\n{text}=======\n{text}>>>>>>> other\n")).unwrap();
    let err = folder.load().err().unwrap();
    assert!(err.contains(&format!("{INDEX_FILE}, line 1")), "{err}");
}

#[test]
fn broken_json_and_a_wrong_shape_are_named() {
    let (manifest, folder) = folder("broken");
    let dir = folder_of(&manifest);
    let page = walk(&dir.join("pages")).remove(0);
    let name = rel_path(dir, &page);
    assert!(folder.load().is_ok());
    std::fs::write(&page, "{\"id\": ").unwrap();
    let err = folder.load().err().unwrap();
    assert!(err.contains(&name) && err.contains("not valid JSON"), "{err}");
    std::fs::write(&page, "[1]").unwrap();
    assert!(folder.load().err().unwrap().contains("expected a JSON object"));
}

#[test]
fn files_changed_outside_are_found_after_a_save() {
    let (manifest, _folder) = folder("outside");
    let dir = folder_of(&manifest);
    assert!(changed_outside(&manifest).is_empty());
    let page = walk(&dir.join("pages")).remove(0);
    std::fs::write(&page, std::fs::read_to_string(&page).unwrap() + " ").unwrap();
    assert_eq!(changed_outside(&manifest), [rel_path(dir, &page)]);
}

#[test]
fn one_backup_a_day_and_pruning_after_an_upgrade() {
    let (manifest, folder) = folder("backup");
    let dir = folder_of(&manifest);
    let prj = demo_project();
    let first = daily(&folder, &prj, NOW, "1.0").unwrap();
    assert!(first.is_some_and(|f| fs::is_file(&f)));
    assert!(daily(&folder, &prj, NOW + 3600, "1.0").unwrap().is_none());
    assert_eq!(backups(dir).len(), 1);
    // Eleven days of backups; the same version prunes nothing.
    for d in 1..=10 {
        daily(&folder, &prj, NOW + d * DAY, "1.0").unwrap();
    }
    assert_eq!(backups(dir).len(), 11);
    // After an upgrade the backups older than seven days go, the others stay.
    let late = NOW + 10 * DAY;
    daily(&folder, &prj, late, "2.0").unwrap();
    let left = backups(dir);
    assert_eq!(left.len(), 8, "{left:?}");
    assert!(left[0].to_string_lossy().contains(&openecraft_parts::date_from_unix(late - 7 * DAY)));
    // Far in the future everything is old, but the newest one is kept.
    daily(&folder, &prj, late + 100 * DAY, "3.0").unwrap();
    assert!(!backups(dir).is_empty());
}

#[test]
fn a_load_writes_the_daily_backup() {
    let (manifest, folder) = folder("load");
    folder.load().unwrap();
    assert_eq!(backups(folder_of(&manifest)).len(), 1);
}
