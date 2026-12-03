use super::*;
use crate::builtin::step_testing::{changes, setup, step};
use crate::builtin::TYPED;
use openecraft_core::changes::Input;
use openecraft_core::sample::demo_project;

/// A project with a defined function identifier, a code and a work area.
fn with_structure() -> Project {
    let mut prj = demo_project();
    prj.structures.define(Aspect::Function, "ZZ", "Zed");
    prj.structures.set_work_area(WorkArea { name: "Area".into(), filter: Dt::default() });
    prj
}

/// The commands of this file that never set the pages, device rows or parts whole.
const TYPED_HERE: [&str; 7] = ["define_structure", "remove_structure", "tidy_structure", "set_structure_aspects", "set_page_tree", "set_work_area", "delete_work_area"];

#[test]
fn the_typed_structure_commands_are_listed_and_have_a_context_body() {
    let (p, _) = setup();
    for name in TYPED_HERE {
        assert!(TYPED.contains(&name), "{name}");
        assert!(p.command(name).unwrap().ctx.is_some(), "{name}");
    }
    for name in ["rename_structure", "add_structure_box", "update_structure_box", "set_letter_code"] {
        assert!(TYPED.contains(&name) && p.command(name).unwrap().ctx.is_some(), "{name}");
    }
}

#[test]
fn the_structure_definitions_are_typed_field_ops() {
    let (p, _) = setup();
    let prj = with_structure();
    let touched = |name: &str, args: serde_json::Value| {
        let after = step(&p, &prj, name, args.clone(), true, &[]);
        assert!(changes(&p, &prj, name, args).contains(Input::Area("structures")), "{name}");
        after
    };
    let after = touched("define_structure", json!({ "aspect": "location", "id": "L1", "description": "Hall" }));
    assert_eq!(after.structures.entry(Aspect::Location, "L1").unwrap().description, "Hall");
    let after = touched("remove_structure", json!({ "aspect": "function", "id": "ZZ" }));
    assert!(after.structures.entry(Aspect::Function, "ZZ").is_none());
    touched("set_work_area", json!({ "name": "Area", "location": "L1" }));
    touched("set_work_area", json!({ "name": "Other" }));
    touched("delete_work_area", json!({ "name": "Area" }));
    touched("set_page_tree", json!({ "levels": "location,function", "numbers": "per_designation" }));
    touched("set_structure_aspects", json!({ "aspects": "function,location" }));
}

#[test]
fn tidy_structure_defines_the_identifiers_in_use() {
    let (p, _) = setup();
    let mut prj = demo_project();
    prj.pages[0].function = "QQ".into();
    let after = step(&p, &prj, "tidy_structure", json!({ "remove_unused": true }), true, &[]);
    assert!(after.structures.entry(Aspect::Function, "QQ").is_some());
}

#[test]
fn renaming_an_identifier_is_one_undoable_step() {
    let (p, _) = setup();
    let mut prj = demo_project();
    prj.pages[0].function = "QQ".into();
    let id = prj.pages[0].id;
    let after = step(&p, &prj, "rename_structure", json!({ "aspect": "function", "id": "QQ", "new_id": "YY" }), true, &[id]);
    assert_eq!(after.pages[0].function, "YY");
}

#[test]
fn structure_boxes_are_undone_with_the_devices_that_follow() {
    let (p, _) = setup();
    let prj = demo_project();
    let page = prj.pages.iter().find(|pg| pg.is_editable()).unwrap();
    let args = json!({ "page": page.name, "x1": 10, "y1": 10, "x2": 80, "y2": 60, "function": "ZZ" });
    step(&p, &prj, "add_structure_box", args, true, &[page.id]);
}

#[test]
fn letter_codes_and_structure_box_edits_are_typed_steps_that_undo() {
    let (p, prj) = setup();
    step(&p, &prj, "set_letter_code", json!({ "class": "relay", "code": "KF" }), true, &[]);
    let page = prj.pages.iter().find(|pg| pg.is_editable()).unwrap();
    let args = json!({ "page": page.name, "x1": 10, "y1": 10, "x2": 80, "y2": 60, "function": "ZZ" });
    let boxed = step(&p, &prj, "add_structure_box", args, true, &[page.id]);
    let id = boxed.pages.iter().find(|pg| pg.id == page.id).unwrap().structure_boxes.last().unwrap().id;
    step(&p, &boxed, "update_structure_box", json!({ "page": page.name, "id": id, "x2": 120, "function": "YY" }), true, &[page.id]);
}
