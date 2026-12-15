use super::*;
use crate::sample;
use crate::storage::{fs, split};

/// The files of a project as a folder holds them: the index named `project.json`, a client file.
fn folder_files(prj: &crate::model::Project) -> Files {
    let mut files = split(prj).unwrap();
    let index = files.remove(INDEX).unwrap();
    files.insert(INDEX_FILE.into(), index);
    files.insert("data/clients/0.json".into(), format("data/clients/0.json", br#"{"computer":"0a95c9cc4d2ee5142e66798c1acc3021"}"#).unwrap());
    files
}

fn cable_project() -> Files {
    let mut prj = sample::example("pump_station").unwrap();
    prj.cables = vec![
        Cable { id: 130, tag: "W1".into(), ..Default::default() },
        Cable { id: 131, tag: "W2".into(), ..Default::default() },
        Cable { id: 300, tag: "W3".into(), ..Default::default() },
    ];
    prj.harnesses.clear();
    folder_files(&prj)
}

fn messages(files: &Files) -> Vec<String> {
    check(files).iter().map(Finding::text).collect()
}

fn text<'a>(files: &'a Files, path: &str) -> &'a str {
    std::str::from_utf8(&files[path]).unwrap()
}

fn page_path(files: &Files) -> String {
    files.keys().find(|p| p.starts_with("pages/")).unwrap().clone()
}

#[test]
fn every_example_checks_clean() {
    for example in sample::EXAMPLES.iter() {
        let files = folder_files(&(example.build)());
        assert_eq!(messages(&files), Vec::<String>::new(), "{}", example.key);
    }
    assert_eq!(messages(&folder_files(&sample::demo_project())), Vec::<String>::new());
}

#[test]
fn fmt_makes_a_hand_edited_file_canonical_and_is_idempotent() {
    let hand = br#"{"name": "Fan", "tag":"-F1",  "id": 17, "length": 60.0,
  "pos": {"x": 1.0,"y": 2}, "list": [1, 2.0]}"#;
    let once = format("x.json", hand).unwrap();
    let canonical = "{\n  \"id\": \"0.17\",\n  \"name\": \"Fan\",\n  \"tag\": \"-F1\",\n  \"length\": 60,\n  \"pos\": {\"x\": 1, \"y\": 2},\n  \"list\": [1, 2]\n}\n";
    assert_eq!(String::from_utf8(once.clone()).unwrap(), canonical);
    assert_eq!(format("x.json", &once).unwrap(), once);
    assert!(format("x.json", b"{\"id\": ").is_err());
    // Every file of a saved project is canonical already.
    for (path, bytes) in &folder_files(&sample::demo_project()) {
        assert_eq!(format(path, bytes).unwrap(), *bytes, "{path}");
    }
}

#[test]
fn check_names_the_file_and_line_of_a_file_that_does_not_parse() {
    let mut files = cable_project();
    let page = page_path(&files);
    let broken = text(&files, &page).replacen("\"description\"", "\"description\" \"", 1);
    files.insert(page.clone(), broken.into_bytes());
    let found = check(&files);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((found[0].file.as_str(), found[0].line), (page.as_str(), 4));
}

#[test]
fn check_finds_a_file_that_does_not_match_its_type() {
    let mut files = cable_project();
    let page = page_path(&files);
    let wrong = text(&files, &page).replacen("\"kind\":", "\"kind\": 5, \"was\":", 1);
    files.insert(page.clone(), wrong.into_bytes());
    let found = check(&files);
    assert!(found.iter().any(|f| f.file == page && f.line > 0), "{found:?}");
    let mut files = cable_project();
    files.insert("data/clients/0.json".into(), b"{\"computer\": 5}".to_vec());
    assert!(messages(&files)[0].starts_with("data/clients/0.json:1:"), "{:?}", messages(&files));
}

#[test]
fn check_finds_malformed_and_duplicate_ids() {
    let mut files = cable_project();
    let page = page_path(&files);
    let first = text(&files, &page).replacen("\"id\": \"0.", "\"id\": \"x.", 1);
    files.insert(page.clone(), first.into_bytes());
    let found = check(&files);
    assert!(found.iter().any(|f| f.file == page && f.line == 2 && f.message.contains("x.")), "{found:?}");

    // The same id in a group file and in a file of its own: the join keeps one silently.
    let mut files = cable_project();
    let group = files.keys().find(|p| p.starts_with("data/cables/0.128")).unwrap().clone();
    files.insert("data/cables/0.130.json".into(), files[&group].clone());
    let found = messages(&files);
    assert!(found.iter().any(|m| m.contains("is defined twice: also in")), "{found:?}");
    assert!(found.iter().any(|m| m.contains("0.130") && m.contains("data/cables/0.128-143.json")), "{found:?}");

    // The same key twice in one file.
    let mut files = cable_project();
    let doubled = text(&files, &group).replacen("\"0.131\": {", "\"0.130\": {", 1);
    files.insert(group, doubled.into_bytes());
    assert!(messages(&files).iter().any(|m| m.contains("0.130 is defined twice")), "{:?}", messages(&files));
}

#[test]
fn check_finds_references_to_missing_objects() {
    let mut files = cable_project();
    let page = page_path(&files);
    let pages: Vec<String> = files.keys().filter(|p| p.starts_with("pages/")).cloned().collect();
    let edited = pages.iter().find(|p| text(&files, p).contains("\"function\": {")).unwrap().clone();
    let broken = text(&files, &edited).replacen("\"function\": {\n    \"id\": \"0.", "\"function\": {\n    \"id\": \"0.9", 1);
    assert_ne!(broken, text(&files, &edited));
    files.insert(edited.clone(), broken.into_bytes());
    let found = check(&files);
    assert!(found.iter().any(|f| f.file == edited && f.message.contains("does not exist")), "{found:?}");
    // The index names a page that is not there; the order of the cables names a cable that is not.
    let mut files = cable_project();
    files.remove(&page);
    assert!(messages(&files).iter().any(|m| m.starts_with("project.json:") && m.contains(&page)), "{:?}", messages(&files));
    let mut files = cable_project();
    files.insert("data/cables/order.json".into(), b"[\"0.130\", \"0.999\"]\n".to_vec());
    assert!(messages(&files).iter().any(|m| m.starts_with("data/cables/order.json:1:") && m.contains("0.999")));
}

#[test]
fn check_finds_a_client_number_without_a_client_file() {
    let mut files = cable_project();
    files.remove("data/clients/0.json");
    let found = messages(&files);
    assert!(found.iter().any(|m| m.contains("Client number 0 has no client file data/clients/0.json")), "{found:?}");
    let mut files = cable_project();
    let group = "data/cables/0.128-143.json";
    let other = text(&files, group).replace("0.130", "7.130");
    files.insert("data/cables/7.128-143.json".into(), other.into_bytes());
    assert!(messages(&files).iter().any(|m| m.contains("Client number 7 has no client file data/clients/7.json")), "{:?}", messages(&files));
}

#[test]
fn check_finds_records_in_the_wrong_file() {
    // A cable in the group of another range.
    let mut files = cable_project();
    let bytes = files.remove("data/cables/0.288-303.json").unwrap();
    files.insert("data/cables/0.304-319.json".into(), bytes);
    let found = messages(&files);
    assert!(found.iter().any(|m| m.starts_with("data/cables/0.304-319.json:") && m.contains("belongs in data/cables/0.288-303.json")), "{found:?}");

    // A part file whose name does not match its number.
    let mut files = cable_project();
    let part = files.keys().find(|p| p.starts_with("data/parts/GEN/")).unwrap().clone();
    let bytes = files.remove(&part).unwrap();
    files.insert("data/parts/GEN/RENAMED.json".into(), bytes);
    let found = messages(&files);
    assert!(found.iter().any(|m| m.starts_with("data/parts/GEN/RENAMED.json:") && m.contains("belongs in")), "{found:?}");

    // A device in a file that does not belong to its tag, and a page under another id.
    let mut files = cable_project();
    let device = files.keys().find(|p| p.starts_with("data/devices/")).unwrap().clone();
    let bytes = files.remove(&device).unwrap();
    files.insert("data/devices/0/other.json".into(), bytes);
    assert!(messages(&files).iter().any(|m| m.starts_with("data/devices/0/other.json:") && m.contains("belongs in")), "{:?}", messages(&files));
    let mut files = cable_project();
    let page = page_path(&files);
    let bytes = files.remove(&page).unwrap();
    files.insert("pages/99999.json".into(), bytes);
    assert!(messages(&files).iter().any(|m| m.starts_with("pages/99999.json:") && m.contains("belongs in")), "{:?}", messages(&files));
}

#[test]
fn show_names_every_id_of_a_page_and_a_group_file() {
    let files = cable_project();
    for path in files.keys().filter(|p| p.starts_with("pages/") || p.starts_with("data/cables/0.")) {
        let shown = show(&files, path).unwrap();
        let has_id = |l: &&str| !l.contains("\"name\":") && l.split('"').any(|t| canonical::parse_id(t).is_some());
        assert!(shown.lines().any(|l| has_id(&l)), "{path}");
        for line in shown.lines().filter(has_id) {
            assert!(line.contains("  // ") && !line.contains("= ?"), "{path}: {line}");
        }
    }
    let group = show(&files, "data/cables/0.128-143.json").unwrap();
    assert!(group.contains("\"id\": \"0.130\",  // 0.130 = W1"), "{group}");
    assert!(show(&files, "pages/nope.json").is_err());
}

#[test]
fn find_device_finds_a_full_tag() {
    let files = cable_project();
    let tag = "=P2+CAB1-F1";
    let hits = find_device(&files, tag);
    let record = hits.iter().find(|h| h.file.starts_with("data/devices/")).unwrap();
    assert!(record.line > 0 && record.record.contains("\"parts\""), "{record:?}");
    let placed = hits.iter().find(|h| h.file.starts_with("pages/")).unwrap();
    assert!(placed.record.contains(&format!("\"tag\": \"{tag}\"")) && placed.record.contains("// "), "{placed:?}");
    assert_eq!(files[&placed.file].split(|b| *b == b'\n').nth(placed.line - 1).map(|l| String::from_utf8_lossy(l).contains(tag)), Some(true));
    assert!(find_device(&files, "=NOPE-X1").is_empty());
}

#[test]
fn the_folder_is_read_through_the_file_system() {
    let dir = std::env::temp_dir().join(format!("oec-inspect-{}", std::process::id()));
    let files = folder_files(&sample::demo_project());
    for (path, bytes) in &files {
        let target = dir.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, bytes).unwrap();
    }
    let read = read_folder(&dir).unwrap();
    assert_eq!(read, files);
    assert_eq!(project_dir(&dir.join("pages")).unwrap(), fs::canonicalize(&dir).unwrap());
    assert!(messages(&read).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

fn harness_project() -> Files {
    use crate::model::harness::{Harness, Node};
    let mut prj = sample::example("pump_station").unwrap();
    let node = |id: &str| Node { id: id.into(), ..Default::default() };
    prj.harnesses = vec![Harness { id: 9000, tag: "=A1-WH1".into(), nodes: vec![node("N1"), node("1.2")], ..Default::default() }];
    folder_files(&prj)
}

#[test]
fn check_accepts_text_ids_of_harness_nodes() {
    assert_eq!(messages(&harness_project()), Vec::<String>::new());
}

#[test]
fn fmt_leaves_defaults_out_of_a_typed_file_and_keeps_a_text_id_a_text() {
    let files = harness_project();
    let path = files.keys().find(|p| p.starts_with("data/harnesses/") && !p.ends_with("order.json")).unwrap().clone();
    let with_default = text(&files, &path).replacen("\"tag\": \"=A1-WH1\",", "\"tag\": \"=A1-WH1\",\n      \"description\": \"\",\n      \"length\": 0.0,", 1);
    assert_ne!(with_default, text(&files, &path));
    assert_eq!(format(&path, with_default.as_bytes()).unwrap(), files[&path]);
    // A file of one line reads its id texts as texts; the node "1.2" must not become an id.
    let compact = serde_json::to_string(&serde_json::from_slice::<serde_json::Value>(&canonical::plain(&files[&path])).unwrap()).unwrap();
    assert!(!compact.contains('\n') && compact.contains("\"id\":\"1.2\""), "{compact}");
    let spread = String::from_utf8(format(&path, compact.as_bytes()).unwrap()).unwrap();
    assert!(!spread.contains("\"id\": \"1.2\"") && spread.contains("\\u0031.2"), "{spread}");
    let mut again = files.clone();
    again.insert(path, spread.into_bytes());
    assert!(messages(&again).is_empty());
}

#[test]
fn check_finds_a_part_a_field_and_a_legacy_record_that_do_not_match_their_type() {
    let mut files = cable_project();
    let part = files.keys().find(|p| p.starts_with("data/parts/GEN/")).unwrap().clone();
    files.insert(part.clone(), text(&files, &part).replacen("\"item\": {", "\"item\": 5, \"was\": {", 1).into_bytes());
    assert!(messages(&files).iter().any(|m| m.starts_with(&format!("{part}:"))), "{:?}", messages(&files));
    let mut files = cable_project();
    files.insert("data/electrical.json".into(), b"[1]\n".to_vec());
    assert!(messages(&files).iter().any(|m| m.starts_with("data/electrical.json:1:")), "{:?}", messages(&files));
    let mut files = cable_project();
    files.insert("data/cables/0/130.json".into(), b"{\n  \"id\": \"0.130\",\n  \"tag\": 5\n}\n".to_vec());
    assert!(messages(&files).iter().any(|m| m.starts_with("data/cables/0/130.json:3:")), "{:?}", messages(&files));
}

#[test]
fn check_accepts_graphics_files_and_finds_one_without_its_page() {
    let mut files = folder_files(&sample::example("pump_station").unwrap());
    let graphics = files.keys().find(|p| p.ends_with(".graphics.json")).unwrap().clone();
    assert_eq!(messages(&files), Vec::<String>::new());
    let page = graphics.replace(".graphics.json", ".json");
    files.remove(&page);
    let found = messages(&files);
    assert!(found.contains(&format!("{graphics}:1: The record refers to {page}, which does not exist")), "{found:?}");
}

#[test]
fn check_names_the_line_of_a_conflict_marker() {
    let mut files = cable_project();
    let part = files.keys().find(|p| p.starts_with("data/parts/GEN/")).unwrap().clone();
    files.insert(part.clone(), format!("{{\n<<<<<<< HEAD\n{}=======\n>>>>>>> theirs\n", text(&files, &part)).into_bytes());
    let found = messages(&files);
    assert!(found.contains(&format!("{part}:2: A merge was left unfinished (conflict marker)")), "{found:?}");
}

#[test]
fn check_accepts_a_folder_whose_named_plot_styles_are_library_files() {
    let mut prj = sample::demo_project();
    prj.plot_table = Some(crate::model::graphics::PlotTable { color_dependent: false, styles: vec![crate::model::graphics::PlotStyle { name: "Thin".into(), ..Default::default() }] });
    let dir = std::env::temp_dir().join(format!("oec-inspect-plot-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    crate::store::ProjectFolder::create(&dir, &prj).unwrap();
    let files = read_folder(&dir).unwrap();
    assert!(text(&files, INDEX_FILE).contains("plot_table"));
    // Only the client number of a folder no editor opened is left: no "missing field".
    assert!(messages(&files).iter().all(|m| m.contains("client file")), "{:?}", messages(&files));
    let _ = std::fs::remove_dir_all(&dir);
}
