use super::*;
use crate::model::harness::Harness;
use crate::model::{Cable, Project};
use crate::objectid;
use crate::storage::merge::merge_file;
use crate::storage::{join, split, split_placed, INDEX};

fn project(ids: &[u64]) -> Project {
    let mut prj = crate::sample::demo_project();
    prj.harnesses.clear();
    prj.cables = ids.iter().map(|&id| Cable { id, tag: format!("W{id}"), ..Default::default() }).collect();
    prj
}

fn cable_files(files: &Files) -> Vec<&str> {
    files.keys().map(String::as_str).filter(|p| p.starts_with("data/cables/") && !p.ends_with("order.json")).collect()
}

#[test]
fn the_path_follows_from_the_id() {
    assert_eq!(group_path("data/cables", 5, 16), "data/cables/0.0-15.json");
    assert_eq!(group_path("data/cables", 16, 16), "data/cables/0.16-31.json");
    assert_eq!(group_path("data/cables", objectid::make(3, 17), 16), "data/cables/3.16-31.json");
    assert_eq!(group_path("data/cables", 300, 256), "data/cables/0.256-511.json");
    assert_eq!(group_path("data/cables", 70, 64), "data/cables/0.64-127.json");
    // Size 1 is a file per record, named by the id.
    assert_eq!(group_path("data/cables", 52, 1), "data/cables/0.52.json");
    assert_eq!(own_path("data/cables", objectid::make(2, 52)), "data/cables/2.52.json");
    let files = split(&project(&[1, 2, 15, 16, 40, objectid::make(3, 1)])).unwrap();
    assert_eq!(cable_files(&files), ["data/cables/0.0-15.json", "data/cables/0.16-31.json", "data/cables/0.32-47.json", "data/cables/3.0-15.json"]);
    // One record after the other, keyed by id.
    let text = String::from_utf8(files["data/cables/0.0-15.json"].clone()).unwrap();
    assert!(text.starts_with("{\n  \"0.1\": {\n    \"id\": \"0.1\",\n    \"tag\": \"W1\""), "{text}");
    assert!(join(&files).unwrap().0 == project(&[1, 2, 15, 16, 40, objectid::make(3, 1)]));
}

#[test]
fn the_group_size_is_a_setting_of_the_project() {
    let mut prj = project(&[1, 2, 17, 40]);
    let mut value = serde_json::to_value(&prj).unwrap();
    value["group_sizes"] = serde_json::json!({"cables": 64, "harnesses": 3});
    prj = serde_json::from_value(value).unwrap();
    assert_eq!(size_of(&prj.extra, "cables"), 64);
    // A size that is none of 1, 16, 64, 256 is the default.
    assert_eq!(size_of(&prj.extra, "harnesses"), 16);
    assert_eq!(size_of(&Extra::default(), "cables"), 16);
    let files = split(&prj).unwrap();
    assert_eq!(cable_files(&files), ["data/cables/0.0-63.json"]);
    // The setting is kept in the index and read back.
    let (back, _) = join(&files).unwrap();
    assert!(back == prj && size_of(&back.extra, "cables") == 64);
    let size1 = serde_json::from_value::<Project>({
        let mut v = serde_json::to_value(&prj).unwrap();
        v["group_sizes"] = serde_json::json!({"cables": 1});
        v
    })
    .unwrap();
    assert_eq!(cable_files(&split(&size1).unwrap()), ["data/cables/0.1.json", "data/cables/0.17.json", "data/cables/0.2.json", "data/cables/0.40.json"]);
}

#[test]
fn a_record_never_changes_file_by_an_edit() {
    let mut prj = project(&[1, 2, 20]);
    let before = split(&prj).unwrap();
    prj.cables[1].tag = "W2-renamed".into();
    prj.cables[1].length = 12.5;
    let after = split(&prj).unwrap();
    assert_eq!(cable_files(&before), cable_files(&after));
    // Only the file of the group of the record changed.
    let changed: Vec<&String> = after.iter().filter(|(path, content)| before.get(*path) != Some(content)).map(|(path, _)| path).collect();
    // (The names of the cables are rows of the index.)
    assert_eq!(changed, ["data/cables/0.0-15.json", "project.oecp"]);
    // The order of the list is kept apart.
    prj.cables.swap(0, 2);
    let (back, _) = join(&split(&prj).unwrap()).unwrap();
    assert_eq!(back.cables.iter().map(|c| c.id).collect::<Vec<_>>(), [20, 2, 1]);
}

#[test]
fn harnesses_are_grouped_too() {
    let mut prj = project(&[]);
    prj.harnesses = vec![Harness { id: 3, tag: "WH1".into(), ..Default::default() }, Harness { id: 18, tag: "WH2".into(), ..Default::default() }];
    let files = split(&prj).unwrap();
    assert!(files.contains_key("data/harnesses/0.0-15.json") && files.contains_key("data/harnesses/0.16-31.json"));
    assert!(join(&files).unwrap().0 == prj);
}

fn with_notes(prj: &mut Project, id: u64, bytes: usize) {
    prj.cables.iter_mut().find(|c| c.id == id).unwrap().cores = "X".repeat(bytes);
}

#[test]
fn a_large_record_moves_out_and_back_with_hysteresis() {
    let mut prj = project(&[1, 2, 3]);
    let mut files = split(&prj).unwrap();
    let known = |files: &Files| {
        let names: BTreeSet<String> = files.keys().cloned().collect();
        move |path: &str| names.contains(path)
    };
    assert_eq!(cable_files(&files), ["data/cables/0.0-15.json"]);
    // Above the limit: a file of its own, the others stay.
    with_notes(&mut prj, 2, LIMIT + 1000);
    files = split_placed(&prj, None, false, &known(&files)).unwrap().0;
    assert_eq!(cable_files(&files), ["data/cables/0.0-15.json", "data/cables/0.2.json"]);
    assert!(files["data/cables/0.0-15.json"].len() < 1000);
    assert!(join(&files).unwrap().0 == prj);
    // Shrunk, but not below the lower limit: stays in its file.
    with_notes(&mut prj, 2, LIMIT - 1000);
    files = split_placed(&prj, None, false, &known(&files)).unwrap().0;
    assert_eq!(cable_files(&files), ["data/cables/0.0-15.json", "data/cables/0.2.json"]);
    // Below it: back in its group, the file of its own is gone.
    with_notes(&mut prj, 2, BACK - 1000);
    files = split_placed(&prj, None, false, &known(&files)).unwrap().0;
    assert_eq!(cable_files(&files), ["data/cables/0.0-15.json"]);
    assert!(join(&files).unwrap().0 == prj);
    // Between the limits and in its group: stays there.
    with_notes(&mut prj, 2, LIMIT - 1000);
    files = split_placed(&prj, None, false, &known(&files)).unwrap().0;
    assert_eq!(cable_files(&files), ["data/cables/0.0-15.json"]);
}

fn group(records: &[(&str, &str)]) -> Vec<u8> {
    let map: BTreeMap<&str, serde_json::Value> = records.iter().map(|(id, tag)| (*id, serde_json::json!({"id": id, "tag": tag}))).collect();
    crate::storage::canonical::file(&map).unwrap()
}

#[test]
fn two_branches_that_change_different_records_of_a_group_file_merge() {
    let base = group(&[("0.1", "W1"), ("0.2", "W2"), ("0.3", "W3")]);
    let ours = group(&[("0.1", "W1x"), ("0.2", "W2"), ("0.3", "W3")]);
    let theirs = group(&[("0.1", "W1"), ("0.2", "W2"), ("0.3", "W3y"), ("0.4", "W4")]);
    let merged = merge_file("data/cables/0.0-15.json", &base, &ours, &theirs).unwrap();
    assert!(merged.conflicts.is_empty(), "{:?}", merged.conflicts);
    assert_eq!(merged.content, group(&[("0.1", "W1x"), ("0.2", "W2"), ("0.3", "W3y"), ("0.4", "W4")]));
    // The same record changed on both sides is a conflict.
    let other = group(&[("0.1", "W1z"), ("0.2", "W2"), ("0.3", "W3")]);
    let merged = merge_file("data/cables/0.0-15.json", &base, &ours, &other).unwrap();
    assert_eq!(merged.conflicts.len(), 1);
}

#[test]
fn a_group_file_new_on_both_sides_merges_record_by_record() {
    let ours = group(&[("0.16", "W16")]);
    let theirs = group(&[("0.17", "W17")]);
    let merged = merge_file("data/cables/0.16-31.json", b"", &ours, &theirs).unwrap();
    assert!(merged.conflicts.is_empty());
    assert_eq!(merged.content, group(&[("0.16", "W16"), ("0.17", "W17")]));
    // The same id for two different new objects is a conflict.
    let clash = group(&[("0.16", "W99")]);
    assert_eq!(merge_file("data/cables/0.16-31.json", b"", &ours, &clash).unwrap().conflicts.len(), 1);
    // A file of one record is merged the same way.
    assert!(merge_file("data/cables/0.52.json", b"", &group(&[("0.52", "a")]), &group(&[("0.52", "a")])).unwrap().conflicts.is_empty());
}

/// The files of a folder written before: one bare record per file, the order by decimal stems.
fn legacy(prj: &Project) -> Files {
    let mut files = split(prj).unwrap();
    files.retain(|path, _| !path.starts_with("data/cables/") && !path.starts_with("data/harnesses/"));
    for cable in &prj.cables {
        files.insert(crate::storage::record_path("data/cables", &cable.id.to_string(), true), serde_json::to_vec(cable).unwrap());
    }
    let order: Vec<String> = prj.cables.iter().map(|c| c.id.to_string()).collect();
    files.insert("data/cables/order.json".into(), serde_json::to_vec(&order).unwrap());
    files
}

#[test]
fn a_folder_with_a_file_per_cable_opens() {
    let mut prj = project(&[7, 3, 40]);
    prj.cables[0].tag = "W7".into();
    let files = legacy(&prj);
    assert!(files.keys().any(|p| p.starts_with("data/cables/") && p.matches('/').count() == 3));
    let (back, _) = join(&files).unwrap();
    assert!(back == prj);
    assert_eq!(crate::storage::legacy_paths(&back).iter().filter(|p| p.starts_with("data/cables/")).count(), 3);
    assert!(files.contains_key(&crate::storage::legacy_paths(&back)[0]));
    assert!(files.contains_key(INDEX));
}
