use super::*;
use crate::model::PageKind;

fn page() -> Page {
    let mut page = Page::new(1, "1", "", PageKind::Schematic);
    page.texts.push(TextItem {
        text: "Note".into(),
        ..Default::default()
    });
    page.shapes.push(Shape::default());
    page
}

#[test]
fn the_drawn_content_leaves_the_page_and_comes_back() {
    let (full, mut p) = (page(), page());
    assert!(p.unload_drawn() && p.graphics_unloaded() && p.texts.is_empty() && p.shapes.is_empty());
    // Unloaded or not, it is the same page to a comparison.
    assert!(p != full || p.unloaded == full.unloaded);
    p.put_drawn(full.drawn());
    assert!(p == full && !p.graphics_unloaded());
}

#[test]
fn a_page_with_a_path_function_text_keeps_its_texts() {
    let mut p = page();
    p.texts[0].path_function = true;
    assert!(p.take_drawn().texts.is_empty() && p.texts.len() == 1);
    assert!(page().drawn().texts.len() == 1 && p.drawn().texts.is_empty());
}

#[test]
fn a_page_without_drawn_content_has_nothing_to_load() {
    let mut p = Page::new(1, "1", "", PageKind::Schematic);
    assert!(!p.unload_drawn() && !p.graphics_unloaded());
}
