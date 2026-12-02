use super::*;
use crate::history::History;
use crate::model::harness::{End, Harness};
use crate::model::inspection::{SourceResult, TestResult};
use crate::model::panel::PvArray;
use crate::model::routing3d::{FrozenRoute, Laying, RouteControl};
use crate::model::wiring::WiringMark;
use crate::structure::{Aspect, Dt};

/// Fields that look like a tag by their name and are none (or are text on purpose).
const NOT_VISITED: &[(&str, &str)] = &[
    ("PlcCard.device", "description of the module, not a device tag"),
    ("Station.device", "description of the head, not a device tag"),
    ("Dock.to", "property key of a placed text"),
    ("ClassRule.a", "name of a collision class"),
    ("ClassRule.b", "name of a collision class"),
    ("PlannedDevice.tag", "tag within the structure of a planned segment, not a device of the project (roadmap 2.2a PR 4)"),
];

/// The fields [`visit`] reaches that the guard test looks for by name.
const VISITED: &[&str] = &[
    "SymbolInst.tag",
    "Wire.cable",
    "ConnDef.cable",
    "CableDef.cable",
    "Cable.tag",
    "Harness.tag",
    "End.device",
    "DeviceGroup.tag",
    "DeviceGroup.members",
    "Place.tag",
    "Bond.a",
    "Bond.b",
    "Accessory.cable",
    "Accessory.at",
    "RouteDef.cable",
    "TestResult.circuit",
    "SourceResult.device",
    "WireTermination.at",
    "WireTermination.to",
    "PvArray.device",
    "PvArray.earthing",
    "PvArray.combiner",
    "Enclosure.device_tag",
    "Enclosure.owner_device",
    "PanelItem.tag",
    "PanelItem.owner_device",
    "Station.tag",
    "BusConnection.cable",
    "PctLoop.devices",
    "ChangeRequest.devices",
    "Subsystem.devices",
    "Subsystem.channel2",
    "WiringMark.from",
    "WiringMark.to",
];

const WATCHED: &[&str] = &["tag", "cable", "device", "device_tag", "owner_device", "circuit", "earthing", "combiner", "devices", "channel2", "members", "at", "from", "to", "a", "b"];

/// The demo project with every kind of field that names the device `-K1`.
fn project() -> Project {
    let mut prj = crate::sample::demo_project();
    assert!(prj.pages.iter().any(|p| p.symbols.iter().any(|s| s.tag == "-K1")));
    prj.layout.frozen.push(FrozenRoute { key: "-K1:13|-X1:1".into(), ..Default::default() });
    prj.layout.controls.push(RouteControl { key: "hose:-X1:2|-K1:14".into(), ..Default::default() });
    prj.layout.laying.insert("-X1:5|-K1:A1".into(), Laying::Wall);
    prj.wiring_marks.push(WiringMark { from: "-K1:13".into(), to: "-X1:1".into(), ..Default::default() });
    prj.inspection.results.push(TestResult { circuit: "-K1".into(), ..Default::default() });
    prj.inspection.sources.push(SourceResult { device: "-K1".into(), ..Default::default() });
    prj.layout.plot.solar.push(PvArray { device: "-K1".into(), earthing: "-K1".into(), combiner: "-K1".into(), ..Default::default() });
    prj.harnesses.push(Harness {
        id: 90,
        tag: "-WH9".into(),
        connections: vec![["-K1:13".into(), "-X1:1".into()]],
        ends: vec![End { device: "-K1".into(), pin: "13".into(), ..Default::default() }],
        ..Default::default()
    });
    prj
}

fn tags_of(kind: Kind, s: &str) -> Vec<String> {
    let tag = |s: &str| s.split(':').next().unwrap_or("").to_string();
    match kind {
        Kind::Device | Kind::Cable => vec![s.to_string()],
        Kind::Pin => vec![tag(s)],
        Kind::Route => s.trim_start_matches("hose:").split('|').map(tag).collect(),
    }
}

/// The texts of the project that still name `tag`.
fn naming(prj: &Project, tag: &str) -> Vec<String> {
    texts(prj).into_iter().filter(|(k, s)| tags_of(*k, s).iter().any(|t| t == tag)).map(|(_, s)| s).collect()
}

#[test]
fn rename_device_leaves_no_field_with_the_old_tag() {
    let mut prj = project();
    let before = naming(&prj, "-K1");
    for field in ["-K1:13|-X1:1", "hose:-X1:2|-K1:14", "-X1:5|-K1:A1", "-K1:13", "-K1"] {
        assert!(before.iter().any(|s| s == field), "the test project has no {field}");
    }
    crate::ops::rename_device(&mut prj, "-K1", "-K10");
    let left = naming(&prj, "-K1");
    assert!(left.is_empty(), "texts that still name -K1: {left:?}");
    for field in ["-K10:13|-X1:1", "hose:-X1:2|-K10:14", "-X1:5|-K10:A1"] {
        assert!(naming(&prj, "-K10").iter().any(|s| s == field), "no {field} after the rename");
    }
    assert_eq!(prj.layout.laying.get("-X1:5|-K10:A1"), Some(&Laying::Wall));
    assert_eq!(prj.harnesses.last().unwrap().connections, vec![["-K10:13".to_string(), "-X1:1".to_string()]]);
}

#[test]
fn each_missed_field_is_renamed() {
    let mut prj = project();
    crate::ops::rename_device(&mut prj, "-K1", "-K10");
    let m = prj.wiring_marks.last().unwrap();
    assert_eq!((m.from.as_str(), m.to.as_str()), ("-K10:13", "-X1:1"));
    assert_eq!(prj.layout.frozen.last().unwrap().key, "-K10:13|-X1:1");
    assert_eq!(prj.layout.controls.last().unwrap().key, "hose:-X1:2|-K10:14");
    assert_eq!(prj.inspection.results.last().unwrap().circuit, "-K10");
    assert_eq!(prj.inspection.sources.last().unwrap().device, "-K10");
    let a = prj.layout.plot.solar.last().unwrap();
    assert_eq!((a.device.as_str(), a.earthing.as_str(), a.combiner.as_str()), ("-K10", "-K10", "-K10"));
    assert_eq!(prj.harnesses.last().unwrap().ends[0].device, "-K10");
}

#[test]
fn a_longer_tag_with_the_same_start_stays() {
    let mut prj = project();
    prj.wiring_marks.push(WiringMark { from: "-K12:1".into(), to: "-K1:2".into(), ..Default::default() });
    prj.layout.frozen.push(FrozenRoute { key: "-K11:1|-K1:2".into(), ..Default::default() });
    crate::ops::rename_device(&mut prj, "-K1", "-K7");
    let m = prj.wiring_marks.last().unwrap();
    assert_eq!((m.from.as_str(), m.to.as_str()), ("-K12:1", "-K7:2"));
    assert_eq!(prj.layout.frozen.last().unwrap().key, "-K11:1|-K7:2");
}

#[test]
fn rename_and_undo_restore_every_field() {
    let mut prj = project();
    let original = prj.clone();
    let mut history = History::new(&prj);
    crate::ops::rename_device(&mut prj, "-K1", "-K10");
    assert!(history.track(&prj, true));
    assert!(naming(&prj, "-K1").is_empty());
    history.undo(&mut prj);
    assert_eq!(texts(&prj), texts(&original));
    assert!(prj == original, "undo of a device rename must restore the project");
    history.redo(&mut prj);
    assert!(naming(&prj, "-K1").is_empty());
}

/// The levels of the tags of a project: aspect and identifier.
fn levels(prj: &Project) -> Vec<(Aspect, String)> {
    let mut all = std::collections::BTreeSet::new();
    for tag in crate::structure::device_tags(prj) {
        let dt = Dt::parse(&tag);
        for a in Aspect::ALL {
            if !dt.get(a).is_empty() {
                all.insert((a as u8, dt.get(a).to_string()));
            }
        }
    }
    for pg in &prj.pages {
        let dt = Dt::of_page(pg);
        for a in Aspect::ALL {
            if !dt.get(a).is_empty() {
                all.insert((a as u8, dt.get(a).to_string()));
            }
        }
    }
    all.into_iter().map(|(a, id)| (Aspect::ALL[Aspect::ALL.iter().position(|x| *x as u8 == a).unwrap()], id)).collect()
}

fn at_or_below(aspect: Aspect, id: &str, level: &str) -> bool {
    id == level || id.strip_prefix(level).is_some_and(|rest| rest.starts_with('.') || (aspect == Aspect::Product && rest.starts_with('-')))
}

#[test]
fn renaming_a_level_leaves_no_field_with_the_old_one() {
    for example in crate::sample::EXAMPLES {
        let prj = (example.build)();
        for (aspect, level) in levels(&prj).into_iter().take(12) {
            let mut renamed = prj.clone();
            let new = format!("{level}Z9");
            if crate::structure::rename(&mut renamed, aspect, &level, &new).is_err() {
                continue;
            }
            for (kind, text) in texts(&renamed) {
                for tag in tags_of(kind, &text) {
                    let dt = Dt::parse(&tag);
                    assert!(!at_or_below(aspect, dt.get(aspect), &level) || dt.get(aspect) == new, "{}: {text} still has {level} after {level} -> {new}", example.key);
                }
            }
            for pg in &renamed.pages {
                let id = Dt::of_page(pg).get(aspect).to_string();
                assert!(!at_or_below(aspect, &id, &level) || id.starts_with(&new), "{}: a page still has {level}", example.key);
            }
        }
    }
}

#[test]
fn hash_is_an_aspect_of_a_tag_and_a_designation() {
    assert!(crate::ops::check_tag("#S1-K1").is_ok(), "{:?}", crate::ops::check_tag("#S1-K1"));
    assert!(crate::ops::check_tag("=A1#S1-K1").is_ok());
    let (dt, codes) = crate::structure::parse_designation("#S1").expect("a designation");
    assert_eq!(dt.other, "S1");
    assert!(codes.is_empty());
    let (dt, codes) = crate::structure::parse_designation("=A1#S1&EFS").expect("a designation");
    assert_eq!((dt.function.as_str(), dt.other.as_str(), codes.get("document").map(String::as_str)), ("A1", "S1", Some("EFS")));
}

#[test]
fn a_repeated_aspect_keeps_the_last_one_today() {
    // Recorded, not wanted: `=A1=B2` cannot be written back from its parts (roadmap 2.2b).
    let dt = Dt::parse("=A1=B2-K1");
    assert_eq!(dt.function, "B2");
    assert_eq!(dt.tag(), "=B2-K1");
}

/// `Struct.field` of every field of `model.rs` and `model/` that has the name of a
/// field that holds a tag.
fn candidates() -> Vec<(String, String)> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let mut files = vec![format!("{root}/model.rs")];
    for entry in std::fs::read_dir(format!("{root}/model")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") && !path.ends_with("tests.rs") {
            files.push(path.to_string_lossy().into_owned());
        }
    }
    let mut found = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let mut current = String::new();
        for line in text.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("pub struct ") {
                current = rest.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("").to_string();
            } else if let Some(rest) = line.strip_prefix("pub ") {
                let Some((name, ty)) = rest.split_once(": ") else { continue };
                if WATCHED.contains(&name) && (ty.starts_with("String,") || ty.starts_with("Vec<String>,")) {
                    found.push((file.rsplit(['/', '\\']).next().unwrap().to_string(), format!("{current}.{name}")));
                }
            }
        }
    }
    found
}

#[test]
fn every_field_that_looks_like_a_tag_is_visited_or_named() {
    let found = candidates();
    assert!(found.len() > 25, "the scan found only {}", found.len());
    for (file, field) in &found {
        let known = VISITED.contains(&field.as_str()) || NOT_VISITED.iter().any(|(f, _)| f == field);
        assert!(known, "model/{file}: {field} looks like a field with a tag. Visit it in structure/tag_fields.rs and add it to VISITED, or add it to NOT_VISITED with the reason");
    }
    for field in VISITED.iter().chain(NOT_VISITED.iter().map(|(f, _)| f)) {
        assert!(found.iter().any(|(_, f)| f == field), "{field} is listed in the test but no such field exists any more");
    }
}
