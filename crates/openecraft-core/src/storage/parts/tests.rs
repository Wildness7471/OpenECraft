use super::*;
use crate::model::Project;
use crate::storage::canonical;
use crate::storage::merge::merge_file;
use crate::storage::{join, split};
use openecraft_parts::Part;

fn part(number: &str) -> Part {
    Part { number: number.into(), description: format!("part {number}"), ..Default::default() }
}

fn project(numbers: &[&str]) -> Project {
    let mut prj = crate::sample::demo_project();
    prj.parts = numbers.iter().map(|n| part(n)).collect();
    prj
}

fn part_files(files: &Files) -> Vec<&str> {
    files.keys().map(String::as_str).filter(|p| p.starts_with("data/parts/") && !p.ends_with("order.json")).collect()
}

#[test]
fn the_path_follows_from_the_part_number() {
    assert_eq!(path("ACME.123-4"), "data/parts/ACME/123-4.json");
    assert_eq!(path("ACME.A.B"), "data/parts/ACME/A.B.json");
    assert_eq!(path("X1"), "data/parts/_/X1.json");
    // A prefix that is `_` or empty never looks like a number without a dot.
    assert_eq!(path("_.X1"), "data/parts/%5F/X1.json");
    assert_eq!(path(".X1"), "data/parts/%2E/X1.json");
    assert_eq!(path("ACME."), "data/parts/ACME/%.json");
    let files = split(&project(&["ACME.1", "ACME.2", "OTHER.7", "LOOSE"])).unwrap();
    assert_eq!(part_files(&files), ["data/parts/ACME/1.json", "data/parts/ACME/2.json", "data/parts/OTHER/7.json", "data/parts/_/LOOSE.json"]);
}

#[test]
fn the_exact_number_is_read_back_from_the_file() {
    let numbers = ["ACME.A/B:C*D?E\"F<G>H|I\\J%K", "ACME.tab\there", "ÄÖ.Ü ß", "ACME.x~12345678", "ACME.ends. ", "ACME.", "", "_.A", ".A", "A..B"];
    let prj = project(&numbers);
    let files = split(&prj).unwrap();
    assert_eq!(part_files(&files).len(), numbers.len());
    for number in numbers {
        let text = String::from_utf8(files[&path(number)].clone()).unwrap();
        let line = serde_json::to_string(number).unwrap();
        assert!(text.contains(&format!("\"key\": {line}")) && text.contains(&format!("\"number\": {line}")), "{number}: {text}");
    }
    // Readers take the number from the file: renamed files give the same parts.
    let mut renamed = Files::new();
    for (i, (p, c)) in files.iter().enumerate() {
        renamed.insert(if p.starts_with("data/parts/") && !p.ends_with("order.json") { format!("data/parts/z/{i}.json") } else { p.clone() }, c.clone());
    }
    assert!(join(&renamed).unwrap().0 == prj);
    assert!(join(&files).unwrap().0 == prj);
}

#[test]
fn every_character_no_file_system_allows_is_escaped() {
    for c in "/\\:*?\"<>|%\u{1}\u{1f}\u{7f}".chars() {
        let name = path(&format!("ACME.a{c}b"));
        let escaped = format!("%{:02X}", c as u32);
        assert!(name.contains(&escaped), "{c:?}: {name}");
        let file = name.strip_prefix("data/parts/ACME/").unwrap();
        assert!(!file.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) && !file.chars().any(char::is_control), "{name}");
    }
    assert!(path("A%B.x").contains("A%25B/"));
    // `%` itself is escaped, so a written escape is never the name of a number.
    assert_ne!(path("ACME.%41"), path("ACME.A"));
    // A trailing dot or space is escaped (Windows drops it), also of the folder.
    assert_eq!(path("ACME.X."), "data/parts/ACME/X%2E.json");
    assert_eq!(path("ACME.X "), "data/parts/ACME/X%20.json");
    assert_eq!(path("ACME .X"), "data/parts/ACME%20/X.json");
    assert_eq!(path("ACME.X. "), "data/parts/ACME/X.%20.json");
}

#[test]
fn the_reserved_names_of_windows_are_written_with_a_percent() {
    for name in RESERVED {
        assert_eq!(path(&format!("ACME.{name}")), format!("data/parts/ACME/%{name}.json"), "{name}");
        assert_eq!(path(&format!("{name}.X")), format!("data/parts/%{name}/X.json"), "{name}");
    }
    // Also with an extension, and in any case.
    assert_eq!(path("ACME.NUL.1"), "data/parts/ACME/%NUL.1.json");
    assert_eq!(path("ACME.CON .1"), "data/parts/ACME/%CON .1.json");
    assert!(path("ACME.nul").starts_with("data/parts/ACME/%nul~"));
    assert_eq!(path("ACME.CONX"), "data/parts/ACME/CONX.json");
    assert_eq!(path("ACME.COM10"), "data/parts/ACME/COM10.json");
}

#[test]
fn numbers_that_differ_only_in_case_land_in_two_files() {
    let numbers = ["ACME.AB", "ACME.Ab", "ACME.aB", "ACME.ab", "acme.AB"];
    let prj = project(&numbers);
    let files = split(&prj).unwrap();
    assert_eq!(part_files(&files).len(), numbers.len());
    // Also where the file system ignores case.
    let lower: std::collections::BTreeSet<String> = part_files(&files).iter().map(|p| p.to_lowercase()).collect();
    assert_eq!(lower.len(), numbers.len(), "{lower:?}");
    assert!(path("ACME.AB").ends_with("/AB.json"));
    assert!(path("ACME.ab").contains("/ab~"));
    // A prefix with a lower-case letter gets a folder of its own, the same for all its parts.
    assert!(path("acme.AB").starts_with("data/parts/acme~"));
    assert_eq!(path("acme.AB").rsplit_once('/').unwrap().0, path("acme.CD").rsplit_once('/').unwrap().0);
    let (back, _) = join(&files).unwrap();
    assert!(back == prj);
}

#[test]
fn a_long_name_is_shortened_with_the_hash() {
    let (a, b) = (format!("ACME.{}1", "X".repeat(150)), format!("ACME.{}2", "X".repeat(150)));
    let (pa, pb) = (path(&a), path(&b));
    assert_ne!(pa, pb);
    assert!(pa.rsplit('/').next().unwrap().chars().count() <= LONG + 5, "{pa}");
    let escaped = format!("ACME.{}%2F", "%".repeat(60));
    assert!(path(&escaped).rsplit('/').next().unwrap().chars().count() <= LONG + 5);
    let prj = project(&[&a, &b]);
    assert!(join(&split(&prj).unwrap()).unwrap().0 == prj);
}

#[test]
fn the_file_equals_the_file_of_the_library() {
    let mut prj = project(&["ACME.1"]);
    prj.parts[0].manufacturer = "Acme".into();
    let files = split(&prj).unwrap();
    let item = serde_json::to_value(&prj.parts[0]).unwrap();
    assert_eq!(files["data/parts/ACME/1.json"], library::part_file("ACME.1", item.clone()).unwrap());
    // The library's envelope in the canonical form: the number is its key, the part its item.
    let text = String::from_utf8(files["data/parts/ACME/1.json"].clone()).unwrap();
    let keys: Vec<&str> = text.lines().filter(|l| l.starts_with("  \"")).map(|l| l.trim().split('"').nth(1).unwrap()).collect();
    assert_eq!(keys, ["id", "name", "format", "kind", "standard", "key", "item"]);
    let file: Value = serde_json::from_str(&text).unwrap();
    assert_eq!((&file["kind"], &file["standard"], &file["key"]), (&Value::from("part"), &Value::from(library::STANDARD), &Value::from("ACME.1")));
    assert_eq!(serde_json::from_value::<Part>(file["item"].clone()).unwrap(), prj.parts[0]);    // The files of the library are no longer written into the folder.
    let mut moved = files.clone();
    assert!(library::extract(&mut moved).unwrap().is_empty());
    assert_eq!(moved, files);
}

#[test]
fn the_order_of_the_parts_is_kept() {
    let prj = project(&["B.2", "A.1", "C.3", "A.0"]);
    let files = split(&prj).unwrap();
    assert!(join(&files).unwrap().0 == prj);
    // Parts missing in the order (as after a merge of two branches that each added one) come last, by number.
    let mut cut = files.clone();
    cut.insert("data/parts/order.json".into(), canonical::file(&["C.3", "B.2"]).unwrap());
    let numbers: Vec<String> = join(&cut).unwrap().0.parts.into_iter().map(|p| p.number).collect();
    assert_eq!(numbers, ["C.3", "B.2", "A.0", "A.1"]);
}

/// A three-way merge of the files as the merge driver does it.
fn merged(base: &Files, ours: &Files, theirs: &Files) -> Files {
    let mut out = Files::new();
    for path in base.keys().chain(ours.keys()).chain(theirs.keys()) {
        let empty = Vec::new();
        let (b, o, t) = (base.get(path).unwrap_or(&empty), ours.get(path).unwrap_or(&empty), theirs.get(path).unwrap_or(&empty));
        let content = if o == t || t == b {
            o.clone()
        } else if o == b {
            t.clone()
        } else {
            let m = merge_file(path, b, o, t).unwrap();
            assert!(m.conflicts.is_empty(), "{path}: {:?}", m.conflicts);
            m.content
        };
        if !content.is_empty() {
            out.insert(path.clone(), content);
        }
    }
    out
}

#[test]
fn branches_that_change_different_parts_merge_without_conflict() {
    let base = project(&["ACME.1", "ACME.2", "ACME.3"]);
    let (mut ours, mut theirs) = (base.clone(), base.clone());
    ours.parts[0].description = "ours".into();
    theirs.parts[2].description = "theirs".into();
    let files = merged(&split(&base).unwrap(), &split(&ours).unwrap(), &split(&theirs).unwrap());
    let back = join(&files).unwrap().0;
    assert_eq!(back.parts[0].description, "ours");
    assert_eq!(back.parts[1], base.parts[1]);
    assert_eq!(back.parts[2].description, "theirs");
    // Each added a part and one removed another: the order merges as well.
    let (mut ours, mut theirs) = (base.clone(), base.clone());
    ours.parts.push(part("NEW.OURS"));
    theirs.parts.push(part("NEW.THEIRS"));
    theirs.parts.remove(1);
    let files = merged(&split(&base).unwrap(), &split(&ours).unwrap(), &split(&theirs).unwrap());
    let mut numbers: Vec<String> = join(&files).unwrap().0.parts.into_iter().map(|p| p.number).collect();
    numbers.sort();
    assert!(numbers.contains(&"NEW.OURS".to_string()) && numbers.contains(&"NEW.THEIRS".to_string()) && !numbers.contains(&"ACME.2".to_string()), "{numbers:?}");
}

#[test]
fn folders_written_before_open() {
    let prj = project(&["ACME.a/b", "ACME.C", "LOOSE"]);
    let mut files = split(&prj).unwrap();
    files.retain(|path, _| !path.starts_with("data/parts/"));
    // One bare record per file in 16 folders, named by stem, and their order.
    let mut order = Vec::new();
    for part in &prj.parts {
        let stem = file_stem(&part.number);
        files.insert(record_path("data/parts", &stem, true), canonical::file(part).unwrap());
        order.push(stem);
    }
    files.insert("data/parts/order.json".into(), canonical::file(&order).unwrap());
    assert!(join(&files).unwrap().0 == prj);
    let named: Vec<String> = legacy_paths(prj.parts.iter().map(|p| p.number.as_str())).into_iter().filter(|p| files.contains_key(p)).collect();
    assert_eq!(named.len(), 3);
}
