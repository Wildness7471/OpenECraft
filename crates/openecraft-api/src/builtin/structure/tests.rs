use super::*;
use crate::builtin::TYPED;
use crate::Plugins;
use openecraft_core::changes::{ChangeSet, Input};
use openecraft_core::engine::{Op, Origin as EngineOrigin};
use openecraft_core::history::History;
use openecraft_core::sample::demo_project;

/// Runs `name` on `prj` as a transaction and checks the step: no `Op::Legacy`, undo restores
/// the project exactly, redo makes the change again; returns the project after it and the
/// change set.
fn step(prj: &Project, name: &str, args: serde_json::Value) -> (Project, ChangeSet) {
    let plugins = Plugins::new(Vec::<String>::new());
    let mut work = prj.clone();
    let mut h = History::new(&work);
    plugins.run_txn(plugins.command(name).unwrap(), &mut h, &mut work, EngineOrigin::Cli, true, args.as_object().unwrap()).unwrap();
    assert_ne!(&work, prj, "{name} changed nothing");
    let entry = h.log().entries().last().unwrap();
    assert!(entry.txn.ops.iter().all(|o| matches!(o, Op::Typed(_))), "{name} produced a Legacy op: {:?}", entry.txn.ops);
    let set = ChangeSet::of_ops(&entry.txn.ops);
    let after = work.clone();
    h.undo(&mut work);
    assert_eq!(&work, prj, "{name}: undo");
    h.redo(&mut work);
    assert_eq!(work, after, "{name}: redo");
    (after, set)
}

#[test]
fn the_structure_commands_are_listed_as_typed() {
    let p = Plugins::new(Vec::<String>::new());
    for s in CTX_COMMANDS {
        assert!(TYPED.contains(&s.name), "{}", s.name);
        assert!(p.command(s.name).unwrap().ctx.is_some());
    }
    // These rename or move devices, which reaches the whole project: not typed yet.
    assert!(["rename_structure", "add_structure_box", "update_structure_box"].iter().all(|n| !TYPED.contains(n)));
}

#[test]
fn defining_and_removing_identifiers_changes_the_structures_table() {
    let prj = demo_project();
    let (defined, set) = step(&prj, "define_structure", json!({ "aspect": "function", "id": "ZZ9", "description": "New" }));
    assert!(set.contains(Input::Area("structures")));
    assert_eq!(defined.structures.entry(Aspect::Function, "ZZ9").unwrap().description, "New");
    let (removed, _) = step(&defined, "remove_structure", json!({ "aspect": "function", "id": "ZZ9" }));
    assert!(removed.structures.entry(Aspect::Function, "ZZ9").is_none());
}

#[test]
fn page_tree_aspects_work_areas_and_tidy_are_typed() {
    let prj = demo_project();
    step(&prj, "set_page_tree", json!({ "levels": "function,location", "numbers": "per_designation" }));
    step(&prj, "set_structure_aspects", json!({ "aspects": "function,location" }));
    let (with_area, _) = step(&prj, "set_work_area", json!({ "name": "Zone", "function": "A*" }));
    step(&with_area, "delete_work_area", json!({ "name": "Zone" }));
    let mut used = prj.clone();
    used.pages[1].function = "QQ7".into();
    step(&used, "tidy_structure", json!({ "define_used": true }));
}
