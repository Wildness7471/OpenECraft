use super::*;
use crate::sample::demo_project;
use crate::storage;

#[test]
fn only_files_of_known_kinds_of_a_standard_are_library_files() {
    for yes in ["library/general/part/a~1.json", "library/general/title_block.order.json", "library/general/symbol/x.json", "library/acme/symbol/x.json", "library/nfpa-2/macro.order.json"] {
        assert!(is_file(yes), "{yes}");
    }
    assert!(is_standard_file("library/acme/symbol/x.json") && !is_standard_file("library/general/symbol/x.json"));
    for no in ["library/macro.json", "library/Other/part/a.json", "library//part/a.json", "library/other/other/a.json", "library/general/other/a.json","library/general/part/a.json.tmp", "library/general/part/a/b.json", "library/general/part", "library/general/part/.json", "data/parts/a.json"] {
        assert!(!is_file(no), "{no}");
    }
}

#[test]
fn extracting_and_restoring_gives_the_files_of_the_project_again() {
    let mut prj = demo_project();
    prj.forms.title_blocks.push(crate::model::forms::Form { name: "TB".into(), ..Default::default() });
    let files = storage::split(&prj).unwrap();
    let mut moved = files.clone();
    let from = extract(&mut moved).unwrap();
    // The parts stay in `data/parts/` (`storage::parts`).
    assert!(!from.iter().any(|p| p.starts_with("data/parts/")) && moved.keys().any(|p| is_file(p)));
    assert!(moved.keys().any(|p| p.starts_with("data/parts/")) && !moved.keys().any(|p| p.starts_with("library/general/part/")));
    // The same bytes under every extraction.
    let mut again = files.clone();
    extract(&mut again).unwrap();
    assert_eq!(again, moved);
    let library: Files = moved.iter().filter(|(p, _)| is_file(p)).map(|(p, c)| (p.clone(), c.clone())).collect();
    let mut back: Files = moved.into_iter().filter(|(p, _)| !is_file(p)).collect();
    restore(&mut back, &library).unwrap();
    assert!(storage::join(&back).unwrap().0 == prj);
}

#[test]
fn an_item_without_a_unique_name_stays_in_the_forms() {
    let mut prj = demo_project();
    for _ in 0..2 {
        prj.forms.title_blocks.push(crate::model::forms::Form { name: "Same".into(), ..Default::default() });
    }
    let mut files = storage::split(&prj).unwrap();
    extract(&mut files).unwrap();
    assert!(!files.keys().any(|p| p.contains("title_block")));
    assert!(std::str::from_utf8(&files["data/forms.json"]).unwrap().contains("Same"));
}

#[test]
fn a_newer_or_damaged_item_file_is_refused_with_its_path() {
    let mut library = Files::new();
    library.insert("library/general/part/a.json".into(), br#"{"format": 99, "id": "", "kind": "part", "standard": "general", "key": "a", "name": "a", "item": {}}"#.to_vec());
    let err = restore(&mut Files::new(), &library).unwrap_err();
    assert!(err.contains("library/general/part/a.json"), "{err}");
    library.insert("library/general/part/a.json".into(), b"{ half".to_vec());
    assert!(restore(&mut Files::new(), &library).unwrap_err().contains("library/general/part/a.json"));
}

#[test]
fn a_property_arrangement_is_a_library_file_of_its_own() {
    let mut prj = demo_project();
    prj.property_db.schemes.push(crate::model::props::Scheme { name: "Contactor".into(), pin_labels: Some(Default::default()), ..Default::default() });
    prj.property_db.symbol_schemes.insert("coil".into(), "Contactor".into());
    let mut files = storage::split(&prj).unwrap();
    extract(&mut files).unwrap();
    let library: Files = files.iter().filter(|(p, _)| is_file(p)).map(|(p, c)| (p.clone(), c.clone())).collect();
    assert!(library.keys().any(|p| p.starts_with("library/general/property_scheme/")), "{:?}", library.keys().collect::<Vec<_>>());
    let mut back: Files = files.into_iter().filter(|(p, _)| !is_file(p)).collect();
    restore(&mut back, &library).unwrap();
    assert!(storage::join(&back).unwrap().0 == prj);
}

/// A project with an item of every kind of the library, with keys a file system refuses.
fn with_every_kind() -> crate::model::Project {
    use crate::model::{forms::Form, panel::PanelMacro, properties::ReplacementTable, props::Scheme, symlib::UserSymbol};
    let mut prj = demo_project();
    prj.symbols.push(UserSymbol { key: "user:a/b".into(), name: "S".into(), ..Default::default() });
    prj.forms.title_blocks.push(Form { name: "TB: 1".into(), ..Default::default() });
    prj.forms.frames.push(serde_json::from_str(r#"{"name": "F*1"}"#).unwrap());
    prj.forms.schemes.push(serde_json::from_str(r#"{"name": "Scheme?"}"#).unwrap());
    prj.layout.macros.push(PanelMacro { name: "motors/direct_on_line/3_kw".into(), ..Default::default() });
    prj.property_db.schemes.push(Scheme { name: "CON".into(), ..Default::default() });
    prj.property_db.functions.push(serde_json::from_str(r#"{"key": "1.10.20/a", "name": "Contact"}"#).unwrap());
    prj.property_db.properties.push(serde_json::from_str(r#"{"id": 65536, "key": "user.\"x\"", "name": "X"}"#).unwrap());
    prj.property_db.replacements.push(ReplacementTable { name: "colours|1".into(), ..Default::default() });
    prj.electrical.rule_sets.push(serde_json::from_str(r#"{"id": "client/1", "name": "Client"}"#).unwrap());
    prj.page_templates.push(serde_json::from_str(r#"{"name": "Motor <3>"}"#).unwrap());
    prj.layers.push(serde_json::from_str(r#"{"name": "Notes: 1"}"#).unwrap());
    prj.layers.push(serde_json::from_str(r#"{"name": "Hidden", "visible": false}"#).unwrap());
    prj.plot_table = Some(crate::model::graphics::PlotTable { color_dependent: false, styles: vec![crate::model::graphics::PlotStyle { name: "Thin/1".into(), ..Default::default() }] });
    prj.forms.reports.insert(crate::model::ReportKind::DeviceList.into(), crate::model::forms::ReportForm { title: "Devices".into(), ..Default::default() });
    // A language called `id` and a translation that reads as an object id are texts, not ids.
    prj.languages.dictionary.insert("Motor: 1/2".into(), [("de".to_string(), "Motor".to_string()), ("id".to_string(), "1.5".to_string())].into());
    prj.languages.dictionary.insert("Pump".into(), [("de".to_string(), "Pumpe".to_string())].into());
    prj
}

const KIND_NAMES: [&str; 16] = [
    "part", "symbol", "title_block", "plot_frame", "macro", "report_scheme", "property_scheme", "function_definition", "property", "table", "rule_set", "page_template", "layer", "plot_style", "report_form",
    "dictionary_entry",
];

/// The item files (library and parts) of the project with IDs from a counter, and the other files.
fn split_library(prj: &crate::model::Project) -> (Files, Files) {
    let mut files = storage::split(prj).unwrap();
    extract(&mut files).unwrap();
    let mut ids = 0;
    keep_ids(&mut files, &|_| None, &mut || {
        ids += 1;
        format!("0194f3a2-7c10-7{ids:03x}-8000-000000000000")
    })
    .unwrap();
    files.into_iter().partition(|(p, _)| is_file(p) || p.starts_with("data/parts/"))
}

#[test]
fn every_kind_is_a_file_of_its_own_that_loads_again() {
    let prj = with_every_kind();
    let (items, rest) = split_library(&prj);
    for kind in KIND_NAMES {
        let at = if kind == "part" { "data/parts/".to_string() } else { format!("library/general/{kind}/") };
        let file = items.keys().find(|p| p.starts_with(&at) && !p.ends_with("/order.json")).unwrap_or_else(|| panic!("{kind}: {:?}", items.keys().collect::<Vec<_>>()));
        let envelope: Envelope = serde_json::from_slice(&plain(&items[file])).unwrap();
        assert_eq!(envelope.kind, kind);
        assert!(is_uuid7(&envelope.id), "{kind}: {}", envelope.id);
        assert!(!file.rsplit('/').next().unwrap().contains(['*', '?', ':', '"', '<', '>', '|']), "{file}");
    }
    let mut back = rest;
    let (library, parts): (Files, Files) = items.into_iter().partition(|(p, _)| is_file(p));
    back.extend(parts);
    restore(&mut back, &library).unwrap();
    assert!(storage::join(&back).unwrap().0 == prj);
}

#[test]
fn keys_that_a_file_system_refuses_keep_their_exact_text_inside() {
    let mut prj = demo_project();
    let keys = ["CON", "a/b:c*?\"", "Key", "key", "x.", "NUL.txt"];
    for key in keys {
        prj.property_db.functions.push(serde_json::from_str(&format!(r#"{{"key": {}}}"#, serde_json::to_string(key).unwrap())).unwrap());
    }
    let (items, rest) = split_library(&prj);
    let names: Vec<&String> = items.keys().filter(|p| p.starts_with("library/general/function_definition/") && !p.ends_with("/order.json")).collect();
    assert_eq!(names.len(), 6);
    // Two keys that differ only in case never share a file, also on a case-insensitive file system.
    assert_eq!(names.iter().map(|n| n.to_lowercase()).collect::<BTreeSet<_>>().len(), 6, "{names:?}");
    assert!(names.iter().all(|n| !n.rsplit('/').next().unwrap().contains(['*', '?', ':', '"', '/'])));
    let found: BTreeSet<String> = names.iter().map(|p| serde_json::from_slice::<Envelope>(&plain(&items[*p])).unwrap().key).collect();
    assert_eq!(found, keys.map(String::from).into());
    let mut back = rest;
    let (library, parts): (Files, Files) = items.into_iter().partition(|(p, _)| is_file(p));
    back.extend(parts);
    restore(&mut back, &library).unwrap();
    assert!(storage::join(&back).unwrap().0 == prj);
}

#[test]
fn ids_are_uuid_version_7_and_a_known_id_is_kept() {
    let ids: BTreeSet<String> = (0..50u64).map(|i| uuid7(1_700_000_000_000 + i, i * 7919, i * 104_729)).collect();
    assert_eq!(ids.len(), 50);
    assert_eq!(uuid7(0x0194_f3a2_7c10, 0xabc, 0), "0194f3a2-7c10-7abc-8000-000000000000");
    assert!(ids.iter().all(|id| is_uuid7(id)));
    assert!(!is_uuid7("0194f3a2-7c10-4000-8000-000000000000") && !is_uuid7(&"a".repeat(32)));
    let prj = with_every_kind();
    let (first, _) = split_library(&prj);
    // Written again over the files on disk: the IDs stay and the minter is not asked.
    let mut again = storage::split(&prj).unwrap();
    extract(&mut again).unwrap();
    keep_ids(&mut again, &|p| first.get(p).cloned(), &mut || panic!("minted")).unwrap();
    let again: Files = again.into_iter().filter(|(p, _)| first.contains_key(p)).collect();
    assert_eq!(again, first);
}

#[test]
fn an_id_derived_from_the_key_is_replaced_once() {
    let prj = with_every_kind();
    let mut files = storage::split(&prj).unwrap();
    extract(&mut files).unwrap();
    let derived = files.clone();
    let mut once = files.clone();
    keep_ids(&mut once, &|p| derived.get(p).cloned(), &mut || uuid7(1_700_000_000_000, 5, 6)).unwrap();
    let envelopes = |files: &Files| -> Vec<Envelope> {
        files.iter().filter(|(p, _)| (is_file(p) || p.starts_with("data/parts/")) && !p.ends_with("order.json")).map(|(_, c)| serde_json::from_slice(&plain(c)).unwrap()).collect()
    };
    assert!(envelopes(&once).iter().all(|e| is_uuid7(&e.id)));
    let mut twice = files;
    keep_ids(&mut twice, &|p| once.get(p).cloned(), &mut || panic!("minted")).unwrap();
    assert_eq!(twice, once);
}

#[test]
fn layers_plot_styles_report_forms_and_dictionary_entries_leave_the_index_and_forms() {
    let prj = with_every_kind();
    let mut files = storage::split(&prj).unwrap();
    extract(&mut files).unwrap();
    let count = |kind: &str| files.keys().filter(|p| p.starts_with(&format!("library/general/{kind}/"))).count();
    assert_eq!((count("layer"), count("plot_style"), count("report_form"), count("dictionary_entry")), (2, 1, 1, 2));
    let index = std::str::from_utf8(&files[storage::INDEX]).unwrap();
    assert!(!index.contains("Notes: 1") && !index.contains("Thin/1") && index.contains("plot_table"), "{index}");
    assert!(!std::str::from_utf8(&files["data/languages.json"]).unwrap().contains("Pump"));
    assert!(!std::str::from_utf8(&files["data/forms.json"]).unwrap().contains("Devices"));
    // The order of the layers is kept, and the kinds are the ones of layout 4.
    assert!(files.keys().filter(|p| is_newer_file(p)).count() >= 4 && !is_newer_file("library/general/part/a.json") && is_file("library/general/layer.order.json"));
    let library: Files = files.iter().filter(|(p, _)| is_file(p)).map(|(p, c)| (p.clone(), c.clone())).collect();
    let mut back: Files = files.into_iter().filter(|(p, _)| !is_file(p)).collect();
    restore(&mut back, &library).unwrap();
    let joined = storage::join(&back).unwrap().0;
    assert_eq!(joined.layers, prj.layers);
    assert!(joined == prj);
}

#[test]
fn a_project_without_the_new_kinds_keeps_its_index_bytes() {
    let mut prj = demo_project();
    prj.layers.clear();
    prj.plot_table = None;
    prj.languages = Default::default();
    prj.forms.reports.clear();
    let files = storage::split(&prj).unwrap();
    let mut moved = files.clone();
    extract(&mut moved).unwrap();
    assert_eq!(moved[storage::INDEX], files[storage::INDEX]);
}

#[test]
fn a_plot_table_without_named_styles_stays_in_the_index() {
    let mut prj = demo_project();
    prj.plot_table = Some(crate::model::graphics::PlotTable { color_dependent: true, styles: vec![Default::default(), Default::default()] });
    let mut files = storage::split(&prj).unwrap();
    extract(&mut files).unwrap();
    assert!(!files.keys().any(|p| p.contains("plot_style")));
    assert!(storage::join(&files).unwrap().0 == prj);
}

#[test]
fn the_items_of_other_standards_are_files_in_a_stable_order() {
    let mut prj = demo_project();
    prj.standards.add_item("acme", "title_block", "a", serde_json::json!({"name": "a"})).unwrap();
    prj.standards.add_item("acme", "symbol", "user:b", serde_json::json!({"key": "user:b"})).unwrap();
    let mut files = storage::split(&prj).unwrap();
    extract(&mut files).unwrap();
    assert!(files.keys().any(|p| p.starts_with("library/acme/title_block/")) && files.keys().any(|p| p.starts_with("library/acme/symbol/")));
    // The same bytes under every extraction, and the order of the items is the order of the model.
    let mut again = storage::split(&prj).unwrap();
    extract(&mut again).unwrap();
    assert_eq!(again, files);
    // An item file of another standard is read with the rest, in the order of standard, kind and key.
    let mut library: Files = files.iter().filter(|(p, _)| is_file(p)).map(|(p, c)| (p.clone(), c.clone())).collect();
    library.insert("library/nfpa/symbol/c.json".into(), wrap(&KINDS[1], "user:c", serde_json::json!({"key": "user:c"})).unwrap());
    let mut back: Files = files.into_iter().filter(|(p, _)| !is_file(p)).collect();
    restore(&mut back, &library).unwrap();
    let keys: Vec<(String, String)> = storage::join(&back).unwrap().0.standards.items().iter().map(|i| (i.standard.clone(), i.key.clone())).collect();
    assert_eq!(keys, [("acme".into(), "user:b".into()), ("acme".into(), "a".into()), ("nfpa".into(), "user:c".into())]);
}

#[test]
fn the_kinds_are_those_the_standards_resolve() {
    assert!(kind_names().eq(crate::standards::kinds()));
    assert_eq!(STANDARD, crate::standards::GENERAL);
}
