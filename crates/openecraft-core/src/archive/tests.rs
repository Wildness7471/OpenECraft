use super::*;
use crate::document::Document;
use crate::model::{Page, PageKind};
use crate::sample::demo_project;

#[test]
fn crc_and_dates() {
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(dos_date("2026-10-24"), (46 << 9) | (10 << 5) | 24);
    assert_eq!(dos_date("yesterday"), (1 << 5) | 1);
}

#[test]
fn zip_files_round_trip() {
    let mut z = ZipWriter::new("2026-01-02");
    z.add("a.txt", b"hello hello hello hello hello hello");
    z.add("b.bin", &[1, 2, 3]);
    z.add("dir/ü.txt", b"");
    let bytes = z.finish();
    assert!(is_archive(&bytes));
    let files = read_zip(&bytes).unwrap();
    assert_eq!(files.len(), 3);
    assert_eq!(files[0], ("a.txt".to_string(), b"hello hello hello hello hello hello".to_vec()));
    assert_eq!(files[1].1, vec![1, 2, 3]);
    assert_eq!(files[2].0, "dir/ü.txt");

    let mut broken = bytes.clone();
    broken[40] ^= 0xff;
    assert!(read_zip(&broken).is_err());
    assert!(read_zip(b"PK").is_err());
}

#[test]
fn archive_contains_project_files_and_manifest() {
    let mut prj = demo_project();
    let id = prj.new_id();
    let mut doc = Page::new(id, "8", "Data sheet", PageKind::Document);
    doc.document = Some(Document::new("sheet.pdf", b"%PDF-1.4 test"));
    prj.pages.push(doc);
    prj.baselines.push(Default::default());
    let opts = ArchiveOptions { comment: "Handover".into(), date: "2026-10-24".into(), pdf: true, compact: true };
    let bytes = archive(&prj, &opts);
    let m = manifest(&bytes).unwrap();
    assert_eq!((m.name.as_str(), m.archived.as_str(), m.comment.as_str(), m.format), ("Demo conveyor", "2026-10-24", "Handover", FORMAT));
    assert_eq!(m.version, ARCHIVE_VERSION);
    // The files of a split project, its index first, and the PDF.
    assert_eq!((m.files.first().map(String::as_str), m.files.last().map(String::as_str)), (Some(storage::INDEX), Some("project.pdf")));
    let embedded: Vec<&String> = m.files.iter().filter(|f| f.starts_with("files/")).collect();
    assert_eq!(embedded.len(), 1);
    assert!(embedded[0].ends_with(".pdf"));
    assert!(m.files.contains(&format!("pages/{}.json", prj.pages[0].id)));
    let files = read_zip(&bytes).unwrap();
    assert_eq!(files.len(), m.files.len() + 1);
    assert_eq!(files.iter().find(|f| &f.0 == embedded[0]).unwrap().1, b"%PDF-1.4 test");
    assert!(!files.iter().any(|f| f.0 == "project.oec"));

    let (back, m2, conv) = restore(&bytes).unwrap();
    assert_eq!(m2, m);
    assert!(conv.message().is_none());
    assert!(back.baselines.is_empty());
    assert_eq!(back.pages, prj.pages);
    let (again, _) = read_project(&bytes).unwrap();
    assert_eq!(again.pages.len(), prj.pages.len());
    // Without the compact option the archive holds the whole project.
    let (whole, _, _) = restore(&archive(&prj, &ArchiveOptions::default())).unwrap();
    assert!(whole == prj);
}

#[test]
fn archives_of_version_1_are_still_read() {
    let prj = demo_project();
    let mut zip = ZipWriter::new("2026-01-02");
    zip.add("project.oec", prj.to_json().as_bytes());
    zip.add("files/8 sheet.pdf", b"%PDF-1.4 test");
    zip.add("manifest.json", br#"{ "generator": "OpenECraft 0.1.1", "format": 2, "name": "Demo conveyor", "comment": "Old", "files": ["project.oec"] }"#);
    let bytes = zip.finish();
    let (back, m, conv) = restore(&bytes).unwrap();
    assert!(back == prj);
    assert_eq!((m.version, m.comment.as_str()), (0, "Old"));
    assert!(conv.message().is_none());

    let mut zip = ZipWriter::new("2026-01-02");
    zip.add("manifest.json", br#"{ "version": 99 }"#);
    zip.add("project.oecp", b"{}");
    assert!(restore(&zip.finish()).unwrap_err().contains("99"));
    let mut zip = ZipWriter::new("2026-01-02");
    zip.add("readme.txt", b"x");
    assert!(restore(&zip.finish()).is_err());
}

#[test]
fn the_same_embedded_file_is_archived_once() {
    let mut prj = demo_project();
    for _ in 0..3 {
        let id = prj.new_id();
        let mut doc = Page::new(id, "8", "Data sheet", PageKind::Document);
        doc.document = Some(Document::new("sheet.pdf", b"%PDF-1.4 test"));
        prj.pages.push(doc);
    }
    let bytes = archive(&prj, &ArchiveOptions::default());
    let m = manifest(&bytes).unwrap();
    assert_eq!(m.files.iter().filter(|f| f.starts_with("files/")).count(), 1);
    assert!(restore(&bytes).unwrap().0 == prj);
}

#[test]
fn old_files_are_converted() {
    let old = r#"{ "info": { "name": "Old" },
        "devices": { "-K1": { "part": "CT-9A-24DC" } },
        "pages": [ { "id": 1, "name": "1", "kind": "Schematic",
            "symbols": [ { "id": 2, "sym": "coil", "tag": "-K1", "props": [ { "kind": "Description" } ] } ] } ],
        "next_id": 3 }"#;
    let (prj, conv) = convert(old).unwrap();
    assert_eq!(conv.from, 0);
    assert!(conv.converted() && !conv.newer());
    assert_eq!(conv.steps.len(), 4);
    assert!(conv.message().unwrap().contains("1"));
    assert_eq!(prj.format, FORMAT);
    assert_eq!(prj.devices["-K1"].parts.len(), 1);
    assert!(prj.to_json().contains(&format!("\"format\": {FORMAT}")));

    let (_, current) = read_project(prj.to_json().as_bytes()).unwrap();
    assert_eq!(current, Conversion { from: FORMAT, steps: Vec::new() });
    let newer = prj.to_json().replace(&format!("\"format\": {FORMAT}"), "\"format\": 99");
    let (_, conv) = convert(&newer).unwrap();
    assert!(conv.newer());
    assert!(conv.message().is_some());
    assert!(convert("{ nope").is_err());
}

#[test]
fn page_aspects_are_written_only_when_used() {
    let mut prj = demo_project();
    let plain = prj.to_json();
    assert!(plain.contains(&format!("\"format\": {FORMAT},")));
    for key in ["designation", "page_aspects", "page_tree", "page_numbers"] {
        assert!(!plain.contains(&format!("\"{key}\"")), "{key} in a file without page aspects");
    }
    prj.pages[1].designation.insert("document".into(), "EFS".into());
    prj.structures.page_tree = vec!["document".into()];
    prj.structures.page_numbers = crate::structure::PageNumbers::PerDesignation;
    let text = prj.to_json();
    assert!(text.starts_with(&format!("{{\n  \"format\": {FORMAT},")), "{}", &text[..40]);
    let (back, conv) = convert(&text).unwrap();
    assert!(!conv.converted() && !conv.newer() && conv.message().is_none());
    assert_eq!((back.format, back.pages[1].designation["document"].as_str()), (FORMAT, "EFS"));
    assert_eq!(back.structures, prj.structures);
    // As the split files and in archives.
    let files = storage::split(&prj).unwrap();
    let texts: Vec<String> = files.values().map(|f| String::from_utf8_lossy(f).replace(' ', "")).collect();
    assert!(texts.iter().any(|t| t.contains(&format!("\"format\":{FORMAT}"))));
    let bytes = archive(&prj, &ArchiveOptions::default());
    let (restored, _, conv) = restore(&bytes).unwrap();
    assert_eq!((conv.from, restored.pages[1].designation.len()), (FORMAT, 1));
    // Values of newer versions do not make the file unreadable.
    let future = text.replace("\"per_designation\"", "\"per_volume\"").replace("\"document\": \"EFS\"", "\"document\": \"EFS\", \"volume\": \"2\"");
    let (later, _) = convert(&future).unwrap();
    assert_eq!(later.structures.page_numbers, crate::structure::PageNumbers::PerSection);
    assert_eq!(later.pages[1].designation["volume"], "2", "unknown page aspects are kept");
    assert_eq!(crate::structure::page_full_name(&later.pages[1]), format!("&EFS/{}", later.pages[1].name));
}

#[test]
fn report_names_replace_the_variant_names_of_format_1() {
    use crate::model::{PageKind, ReportKind};
    let old = r#"{ "format": 1, "info": { "name": "Old" },
        "pages": [ { "id": 1, "name": "5", "kind": { "Report": "DeviceList" } } ],
        "report_blocks": [ { "name": "b", "kind": "TerminalDiagram" } ],
        "forms": { "reports": { "BillOfMaterials": { "title": "BOM" } } },
        "next_id": 2 }"#;
    let (prj, conv) = convert(old).unwrap();
    assert_eq!(conv.from, 1);
    assert!(conv.steps.iter().any(|s| s.starts_with("3 report references")), "{:?}", conv.steps);
    assert_eq!(prj.pages[0].kind, PageKind::Report(ReportKind::DeviceList.into()));
    assert_eq!(prj.report_blocks[0].kind.as_str(), "terminal_diagram");
    assert_eq!(prj.forms.reports.keys().map(|k| k.as_str()).collect::<Vec<_>>(), ["bill_of_materials"]);
    let json = prj.to_json();
    assert!(json.contains("\"Report\": \"device_list\"") && json.contains("\"bill_of_materials\""), "{json}");
    // Reports of plugins keep their names.
    let (again, _) = convert(&json.replace("device_list", "my_plugin_report")).unwrap();
    assert_eq!(again.pages[0].kind, PageKind::Report(crate::model::ReportId::new("my_plugin_report")));
}

#[test]
fn packed_projects_are_small_and_read_back() {
    let prj = crate::sample::demo_project();
    let packed = pack(&prj);
    assert!(packed.len() * 4 < prj.to_json().len(), "{} vs {}", packed.len(), prj.to_json().len());
    assert_eq!(unpack(&packed).unwrap().pages.len(), prj.pages.len());
    assert!(unpack("{}").is_err());
    assert!(unpack("oec-deflate-base64:!!").is_err());
}

#[test]
fn zip_bombs_are_refused() {
    let mut z = ZipWriter::new("2026-01-02");
    z.add("zeros.bin", &vec![0u8; 1 << 20]);
    z.add("small.txt", b"x");
    let bytes = z.finish();
    assert!(bytes.len() < 1 << 16, "deflated");
    assert_eq!(crate::zip::read_zip_limited(&bytes, (1 << 20) + 1).unwrap().len(), 2);
    let err = crate::zip::read_zip_limited(&bytes, 1 << 20).unwrap_err();
    assert!(err.contains("more than"), "{err}");
}

#[test]
fn user_properties_of_older_files_get_ids_when_converted() {
    let old = r#"{ "format": 2, "info": { "name": "Old" },
        "property_db": { "properties": [ { "key": "user.a", "name": "A" }, { "key": "user.b" } ] } }"#;
    let (prj, conv) = convert(old).unwrap();
    assert_eq!(prj.property_db.properties[1].name, "user.b", "an empty name is filled from the key");
    assert!(conv.steps.iter().any(|s| s.contains("2 user properties")), "{:?}", conv.steps);
    let ids: Vec<u32> = prj.property_db.properties.iter().map(|d| d.id.0).collect();
    assert_eq!(ids, vec![1 << 16, (1 << 16) + 1]);
    let (again, conv) = convert(&prj.to_json()).unwrap();
    assert!(conv.steps.is_empty());
    assert_eq!(again.property_db, prj.property_db);
}

/// One fixture per format version `convert` still reads (see `fixtures/`).
const FIXTURES: [(u32, &str); 4] = [
    (0, include_str!("fixtures/format0.oec")),
    (1, include_str!("fixtures/format1.oec")),
    (2, include_str!("fixtures/format2.oec")),
    (3, include_str!("fixtures/format3.oec")),
];

/// The project file in an archive of version 1.
fn archive_of_version_1(text: &str) -> Vec<u8> {
    let mut zip = ZipWriter::new("2026-01-02");
    zip.add(PROJECT_FILE, text.as_bytes());
    zip.add(MANIFEST_FILE, br#"{ "generator": "OpenECraft 0.1.1", "format": 1, "files": ["project.oec"] }"#);
    zip.finish()
}

#[test]
fn every_old_fixture_upgrades_on_open() {
    for (from, text) in FIXTURES {
        for bytes in [text.as_bytes().to_vec(), archive_of_version_1(text)] {
            let (prj, conv) = read_project(&bytes).unwrap_or_else(|e| panic!("format {from}: {e}"));
            assert_eq!(conv.from, from);
            assert!(conv.converted() && !conv.newer() && !conv.steps.is_empty(), "format {from}: {:?}", conv.steps);
            assert_eq!(prj.format, FORMAT);
            // Only the current format is written, and it is read without a step.
            let (again, conv) = read_project(prj.to_json().as_bytes()).unwrap();
            assert_eq!(conv, Conversion { from: FORMAT, steps: Vec::new() });
            assert!(again == prj, "format {from}");
        }
    }
}

#[test]
fn the_steps_of_each_fixture_are_reported() {
    let steps = |from: usize| convert(FIXTURES[from].1).unwrap().1.steps;
    let has = |from: usize, text: &str| assert!(steps(from).iter().any(|s| s.contains(text)), "format {from}: {:?}", steps(from));
    has(0, "single part assignments");
    has(0, "placed properties converted");
    has(0, "file format version added");
    has(0, "hidden ids added to 1 devices");
    has(1, "3 report references");
    has(2, "2 user properties");
    assert_eq!(steps(3), vec!["2 custom property values moved to property rows".to_string()]);
    let (prj, _) = convert(FIXTURES[3].1).unwrap();
    assert_eq!(prj.devices["-M1"].values.keys().map(String::as_str).collect::<Vec<_>>(), ["device.technical"]);
}

/// The JSON of a project with a field no version knows at every level that keeps
/// them: the project, a page, a placed symbol, a wire, a text, a device, a cable and
/// a property definition.
fn with_unknown_fields() -> (Project, serde_json::Value) {
    use serde_json::json;
    let mut prj = demo_project();
    let note = crate::model::properties::PropDef { key: "user.note".into(), name: "Note".into(), class: crate::model::properties::ObjectClass::Device, ..Default::default() };
    crate::properties::define(&mut prj, note).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&prj.to_json()).unwrap();
    let future = |level: &str| json!({ "level": level, "nested": { "list": [1, 2.5, "x", null, true] } });
    let filled = |p: &serde_json::Value, list: &str| p[list].as_array().is_some_and(|l| !l.is_empty());
    v["x_project"] = future("project");
    let page = v["pages"].as_array_mut().unwrap().iter_mut().find(|p| filled(p, "symbols") && filled(p, "wires") && filled(p, "texts")).expect("a page with symbols, wires and texts");
    page["x_page"] = future("page");
    page["symbols"][0]["x_symbol"] = future("symbol");
    page["wires"][0]["x_wire"] = future("wire");
    page["texts"][0]["x_text"] = future("text");
    let device = v["devices"].as_object_mut().unwrap().values_mut().next().expect("a device");
    device["x_device"] = future("device");
    v["cables"][0]["x_cable"] = future("cable");
    v["property_db"]["properties"][0]["x_definition"] = future("definition");
    (Project::from_json(&v.to_string()).unwrap(), v)
}

fn json_of(prj: &Project) -> serde_json::Value {
    serde_json::from_str(&prj.to_json()).unwrap()
}

#[test]
fn unknown_fields_survive_open_and_save() {
    let (prj, original) = with_unknown_fields();
    assert!(!prj.extra.is_empty() && !prj.cables[0].extra.is_empty() && !prj.property_db.properties[0].extra.is_empty());
    assert_eq!(json_of(&prj), original, "single file");
    assert_eq!(json_of(&read_project(prj.to_json().as_bytes()).unwrap().0), original, "single file, twice");
    let (back, _, conv) = restore(&archive(&prj, &ArchiveOptions::default())).unwrap();
    assert!(conv.steps.is_empty());
    assert_eq!(json_of(&back), original, "archive");
    assert_eq!(json_of(&unpack(&pack(&prj)).unwrap()), original, "packed");
}

#[test]
fn unknown_fields_survive_the_split_into_files() {
    let (prj, original) = with_unknown_fields();
    let files = storage::split(&prj).unwrap();
    let holds = |folder: &str, text: &str| files.iter().any(|(n, c)| n.starts_with(folder) && String::from_utf8_lossy(c).contains(text));
    // The project's own go to the index, the others to the files of their records.
    assert!(holds(storage::INDEX, "x_project"));
    assert!(holds("pages/", "x_symbol") && holds("pages/", "x_wire") && holds("pages/", "x_text") && holds("pages/", "x_page"));
    assert!(holds("data/devices/", "x_device"));
    assert!(holds("data/cables/", "x_cable"));
    assert!(holds("data/property_db", "x_definition"));
    let (back, conv) = storage::join(&files).unwrap();
    assert!(conv.steps.is_empty());
    assert_eq!(json_of(&back), original, "split project");
    // Saving again changes no file, and a change to a page writes only that page.
    assert_eq!(storage::split(&back).unwrap(), files);
    let mut edited = back.clone();
    edited.pages[0].name = "renamed".into();
    let (changed, _) = storage::split_since(&edited, Some(&back)).unwrap();
    assert!(!changed.is_empty() && changed.len() < files.len() / 2, "{} of {}", changed.len(), files.len());
}

#[test]
fn unknown_fields_survive_the_conversion_of_an_old_file() {
    let mut old: serde_json::Value = serde_json::from_str(FIXTURES[3].1).unwrap();
    old["x_project"] = serde_json::json!({ "a": 1 });
    old["pages"][0]["x_page"] = serde_json::json!("p");
    old["devices"]["-M1"]["x_device"] = serde_json::json!([1, 2]);
    old["property_db"]["properties"][0]["x_definition"] = serde_json::json!(true);
    let (prj, conv) = convert(&old.to_string()).unwrap();
    assert_eq!(conv.from, 3);
    let saved = json_of(&prj);
    for (path, value) in [
        ("/x_project", old["x_project"].clone()),
        ("/pages/0/x_page", old["pages"][0]["x_page"].clone()),
        ("/devices/-M1/x_device", old["devices"]["-M1"]["x_device"].clone()),
        ("/property_db/properties/0/x_definition", true.into()),
    ] {
        assert_eq!(saved.pointer(path), Some(&value), "{path}");
    }
}

#[test]
fn a_file_of_a_newer_format_keeps_what_this_version_does_not_know() {
    let (_, original) = with_unknown_fields();
    let mut newer = original.clone();
    newer["format"] = serde_json::json!(FORMAT + 1);
    let (read, conv) = convert(&newer.to_string()).unwrap();
    assert!(conv.newer());
    let mut saved = json_of(&read);
    // Saving writes the current format; everything else is as it was.
    assert_eq!(saved["format"], FORMAT);
    saved["format"] = original["format"].clone();
    assert_eq!(saved, original);
}
