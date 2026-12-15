use super::*;
use crate::model::{ImageItem, PageKind, Shape, TextItem};
use crate::sample::{demo_project, EXAMPLES};
use crate::storage::{join, split, Files};

/// Every field of `Page`: a new field fails to compile here, and the test below fails until it
/// is listed on one side. A field any check, report, connection or cross reference reads is
/// engineering (the table in `docs/architecture/storage.md`).
const ENGINEERING: [&str; 30] = [
    "id", "name", "description", "section", "assignment", "function", "installation", "location", "other", "product", "designation", "locked", "generated", "condition", "title_block", "frame", "scale", "kind",
    "plan", "model", "report", "symbols", "wires", "conn_defs", "cable_defs", "junctions", "values", "macro_boxes", "structure_boxes", "moved_lines",
];

fn fields_of_page(pg: &Page) -> Vec<&'static str> {
    let Page {
        id: _,
        name: _,
        description: _,
        section: _,
        assignment: _,
        function: _,
        installation: _,
        location: _,
        other: _,
        product: _,
        designation: _,
        locked: _,
        generated: _,
        condition: _,
        title_block: _,
        frame: _,
        scale: _,
        document: _,
        kind: _,
        plan: _,
        model: _,
        report: _,
        symbols: _,
        wires: _,
        texts: _,
        shapes: _,
        dimensions: _,
        images: _,
        conn_defs: _,
        cable_defs: _,
        junctions: _,
        values: _,
        macro_boxes: _,
        structure_boxes: _,
        moved_lines: _,
        extra: _,
        unloaded: _,
    } = pg;
    vec![
        "id", "name", "description", "section", "assignment", "function", "installation", "location", "other", "product", "designation", "locked", "generated", "condition", "title_block", "frame", "scale",
        "document", "kind", "plan", "model", "report", "symbols", "wires", "texts", "shapes", "dimensions", "images", "conn_defs", "cable_defs", "junctions", "values", "macro_boxes", "structure_boxes", "moved_lines",
    ]
}

#[test]
fn every_field_of_a_page_is_on_one_side() {
    let mut listed: Vec<&str> = ENGINEERING.iter().chain(GRAPHICS.iter()).copied().collect();
    let mut fields = fields_of_page(&Page::default());
    listed.sort_unstable();
    fields.sort_unstable();
    assert_eq!(listed, fields);
    assert!(ENGINEERING.iter().all(|f| !GRAPHICS.contains(f)));
}

fn page_path(prj: &crate::model::Project, i: usize) -> String {
    format!("pages/{}.json", prj.pages[i].id)
}

fn drawn_project() -> crate::model::Project {
    let mut prj = demo_project();
    let (a, b, c) = (prj.new_id(), prj.new_id(), prj.new_id());
    prj.pages[0].texts.push(TextItem { id: a, text: "Note".into(), ..Default::default() });
    prj.pages[0].shapes.push(Shape { id: b, ..Default::default() });
    prj.pages[0].images.push(ImageItem { id: c, ..Default::default() });
    prj
}

fn changed(a: &Files, b: &Files) -> Vec<String> {
    a.keys().chain(b.keys()).filter(|k| a.get(*k) != b.get(*k)).cloned().collect::<BTreeSet<_>>().into_iter().collect()
}

#[test]
fn a_page_without_drawn_content_has_no_graphics_file() {
    let mut prj = demo_project();
    prj.pages[0].texts.clear();
    prj.pages[0].shapes.clear();
    prj.pages[0].dimensions.clear();
    prj.pages[0].images.clear();
    prj.pages[0].document = None;
    let files = split(&prj).unwrap();
    assert!(!files.contains_key(&graphics_of(&page_path(&prj, 0))));
    // Removing the last drawn object removes the file.
    let mut drawn = prj.clone();
    let id = drawn.new_id();
    drawn.pages[0].texts.push(TextItem { id, ..Default::default() });
    let with = split(&drawn).unwrap();
    assert!(with.contains_key(&graphics_of(&page_path(&drawn, 0))));
    assert_eq!(changed(&files, &with), [graphics_of(&page_path(&drawn, 0))]);
}

#[test]
fn an_edit_of_a_free_text_changes_only_the_graphics_file() {
    let prj = drawn_project();
    let before = split(&prj).unwrap();
    let mut edited = prj.clone();
    edited.pages[0].texts[0].text = "Another note".into();
    edited.pages[0].shapes[0].a.x += 10.0;
    assert_eq!(changed(&before, &split(&edited).unwrap()), [graphics_of(&page_path(&prj, 0))]);
    // An edit of a symbol changes only the engineering file.
    let mut moved = prj.clone();
    let with_symbols = prj.pages.iter().position(|pg| !pg.symbols.is_empty()).unwrap();
    moved.pages[with_symbols].symbols[0].pos.x += 10.0;
    assert_eq!(changed(&before, &split(&moved).unwrap()), [page_path(&prj, with_symbols)]);
}

#[test]
fn split_since_leaves_out_both_files_of_an_unchanged_page() {
    let prj = drawn_project();
    let mut edited = prj.clone();
    edited.pages[1].name = "other".into();
    let (files, kept) = crate::storage::split_since(&edited, Some(&prj)).unwrap();
    assert!(!files.keys().any(|k| k.starts_with(&page_path(&prj, 0).replace(".json", ""))));
    assert!(kept.covers(&page_path(&prj, 0)) && kept.covers(&graphics_of(&page_path(&prj, 0))));
}

#[test]
fn path_function_texts_keep_the_order_of_the_texts() {
    let mut prj = drawn_project();
    let id = prj.new_id();
    prj.pages[0].texts.push(TextItem { id, text: "Path".into(), path_function: true, ..Default::default() });
    let last = prj.new_id();
    prj.pages[0].texts.push(TextItem { id: last, text: "After".into(), ..Default::default() });
    let files = split(&prj).unwrap();
    let engineering = String::from_utf8(files[&page_path(&prj, 0)].clone()).unwrap();
    assert!(engineering.contains("\"Path\"") && engineering.contains("\"After\""));
    assert!(join(&files).unwrap().0 == prj);
}

#[test]
fn examples_round_trip_with_graphics_files() {
    let mut with_graphics = 0;
    for prj in [demo_project(), drawn_project()].into_iter().chain(EXAMPLES.iter().map(|e| (e.build)())) {
        let files = split(&prj).unwrap();
        with_graphics += files.keys().filter(|k| k.ends_with(".graphics.json")).count();
        assert!(join(&files).unwrap().0 == prj, "{}", prj.info.name);
        assert!(split(&join(&files).unwrap().0).unwrap() == files, "{}", prj.info.name);
        // A graphics file never holds an engineering field.
        for (path, content) in files.iter().filter(|(k, _)| k.ends_with(".graphics.json")) {
            let fields: Fields = serde_json::from_slice(&crate::storage::canonical::plain(content)).unwrap();
            assert!(fields.keys().all(|k| GRAPHICS.contains(&k.as_str())), "{path}");
        }
    }
    assert!(with_graphics > 0);
}

/// The folders of the first files of layout 2 hold the whole page in one file.
fn single_file_pages(files: &Files) -> Files {
    let mut out = files.clone();
    for (path, content) in files.iter().filter(|(k, _)| k.ends_with(".graphics.json")) {
        let page = path.replace(".graphics.json", ".json");
        let mut whole: Fields = serde_json::from_slice(&crate::storage::canonical::plain(&files[&page])).unwrap();
        whole.extend(serde_json::from_slice::<Fields>(&crate::storage::canonical::plain(content)).unwrap());
        out.insert(page, crate::storage::canonical::file(&whole).unwrap());
        out.remove(path);
    }
    out
}

#[test]
fn a_folder_with_whole_page_files_still_opens() {
    for prj in [drawn_project()].into_iter().chain(EXAMPLES.iter().map(|e| (e.build)())) {
        let files = split(&prj).unwrap();
        let old = single_file_pages(&files);
        assert!(old.keys().all(|k| !k.ends_with(".graphics.json")));
        assert!(join(&old).unwrap().0 == prj, "{}", prj.info.name);
        // Saved again, the pages are in two files.
        assert!(split(&join(&old).unwrap().0).unwrap() == files, "{}", prj.info.name);
    }
}

#[test]
fn a_document_page_keeps_its_file_in_the_graphics_file() {
    let mut prj = demo_project();
    let id = prj.new_id();
    let mut doc = Page::new(id, "9", "Data sheet", PageKind::Document);
    doc.document = Some(crate::document::Document::new("sheet.pdf", b"%PDF-1.4 test"));
    prj.pages.push(doc);
    let files = split(&prj).unwrap();
    let path = graphics_of(&format!("pages/{id}.json"));
    assert!(String::from_utf8(files[&path].clone()).unwrap().contains("file:files/"));
    assert!(join(&files).unwrap().0 == prj);
}

#[test]
fn texts_in_both_files_of_a_page_are_kept() {
    let mut prj = demo_project();
    let (a, b) = (prj.new_id(), prj.new_id());
    prj.pages[0].texts = vec![TextItem { id: a, text: "Path".into(), path_function: true, ..Default::default() }];
    let mut files = split(&prj).unwrap();
    // The other side added a free text: a graphics file with `texts` beside the engineering `texts`.
    let mut other = prj.clone();
    other.pages[0].texts = vec![TextItem { id: b, text: "Free".into(), ..Default::default() }];
    let drawn = graphics_of(&page_path(&prj, 0));
    files.insert(drawn.clone(), split(&other).unwrap().remove(&drawn).unwrap());
    let (joined, _) = join(&files).unwrap();
    assert_eq!(joined.pages[0].texts.iter().map(|t| t.text.as_str()).collect::<Vec<_>>(), ["Path", "Free"]);
    // Any other field in both files is refused.
    files.insert(drawn, b"{
  \"id\": \"1.1\"
}
".to_vec());
    assert!(join(&files).is_err());
}
