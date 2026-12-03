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

#[test]
fn the_rows_of_the_levels_follow_a_command_in_its_own_step_and_a_rename_keeps_their_ids() {
    let (p, prj) = setup();
    let row = |prj: &Project, aspect: Aspect, id: &str| prj.structures.segment(aspect, id).map(|s| s.id);
    let mut current = prj.clone();
    current.sync_device_ids();
    assert_eq!(current, prj, "the project is current");
    let page = prj.pages.iter().find(|pg| pg.is_editable()).unwrap();
    // A new identifier gets its rows (and those of the levels above) with the command, and the undo takes them away.
    let args = json!({ "page": page.name, "function": "QQ.7", "location": "NEWPLACE" });
    let after = step(&p, &prj, "set_page", args, true, &[page.id]);
    let (above, level) = (row(&after, Aspect::Function, "QQ"), row(&after, Aspect::Function, "QQ.7"));
    assert!(above.is_some() && level.is_some() && above != level);
    assert!(row(&after, Aspect::Location, "NEWPLACE").is_some() && row(&prj, Aspect::Function, "QQ.7").is_none());
    // A rename moves the row: the id stays, and the level above is not touched.
    let renamed = step(&p, &after, "rename_structure", json!({ "aspect": "function", "id": "QQ.7", "new_id": "QQ.8" }), true, &[page.id]);
    assert_eq!((row(&renamed, Aspect::Function, "QQ"), row(&renamed, Aspect::Function, "QQ.8")), (above, level));
    assert!(row(&renamed, Aspect::Function, "QQ.7").is_none());
    // A definition keeps the id of the identifier in use.
    let defined = step(&p, &renamed, "define_structure", json!({ "aspect": "function", "id": "QQ.8", "description": "Eight" }), true, &[]);
    assert_eq!(row(&defined, Aspect::Function, "QQ.8"), level);
    assert!(defined.structures.entry(Aspect::Function, "QQ.8").is_some());
}

#[test]
fn deleting_a_structure_box_drops_the_rows_only_its_devices_needed_in_the_same_step() {
    let (p, prj) = setup();
    let symbols = prj.symbol_table();
    let is_main = |sym: &str| matches!(symbols.get(sym).map(|d| d.func), Some(openecraft_core::symbols::Func::Main { .. }));
    let page = prj.pages.iter().find(|pg| pg.is_editable() && pg.symbols.iter().any(|s| is_main(&s.sym) && !s.tag.is_empty())).unwrap();
    let pos = page.symbols.iter().find(|s| is_main(&s.sym) && !s.tag.is_empty()).unwrap().pos;
    let args = json!({ "page": page.name, "x1": pos.x - 10.0, "y1": pos.y - 10.0, "x2": pos.x + 10.0, "y2": pos.y + 10.0, "function": "ZZ" });
    let boxed = step(&p, &prj, "add_structure_box", args, true, &[page.id]);
    assert!(boxed.structures.segment(Aspect::Function, "ZZ").is_some());
    let id = boxed.pages.iter().find(|pg| pg.id == page.id).unwrap().structure_boxes.last().unwrap().id;
    let after = step(&p, &boxed, "delete_items", json!({ "page": page.name, "ids": [id] }), true, &[page.id]);
    assert!(openecraft_core::structure::device_tags(&after).iter().all(|t| !t.contains("ZZ")), "the devices followed");
    assert!(after.structures.segment(Aspect::Function, "ZZ").is_none());
}
