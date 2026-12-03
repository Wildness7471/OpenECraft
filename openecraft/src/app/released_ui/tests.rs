use super::*;
use openecraft_core::{ops, revision, subproject};

fn released_app() -> (App, String) {
    let ctx = egui::Context::default();
    let mut app = App::new(&eframe::CreationContext::_new_kittest(ctx));
    let mut prj = openecraft_core::sample::demo_project();
    revision::create(&mut prj, "A", "2026-10-01", "T. Tester", "First release", true);
    let tag = prj.pages.iter().flat_map(|p| &p.symbols).map(|s| s.tag.clone()).find(|t| !t.is_empty()).unwrap();
    app.replace_project(prj, None);
    (app, tag)
}

#[test]
fn the_prompt_is_offered_for_released_pages() {
    let (mut app, tag) = released_app();
    let refusal = ops::rename_released(&app.session.prj, &tag);
    assert!(app.ask_next_revision("rename_device", refusal, |_| Ok(())));
    assert!(app.released.is_some());
}

#[test]
fn pages_a_subproject_holds_get_no_prompt() {
    let (mut app, tag) = released_app();
    let ids = ops::rename_released(&app.session.prj, &tag).pages;
    let mut prj = app.session.prj.clone();
    subproject::extract(&mut prj, "sub", "", &ids, "2026-10-02").unwrap();
    app.replace_project(prj, None);
    let refusal = ops::rename_released(&app.session.prj, &tag);
    assert!(!app.ask_next_revision("rename_device", refusal, |_| Ok(())));
    assert!(app.released.is_none());
}
