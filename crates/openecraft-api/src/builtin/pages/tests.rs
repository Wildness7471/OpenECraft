use super::*;
use crate::builtin::TYPED;
use crate::Plugins;
use openecraft_core::changes::{ChangeSet, Input};
use openecraft_core::engine::{Op, Origin as EngineOrigin};
use openecraft_core::history::History;
use openecraft_core::sample::demo_project;
use serde_json::Map;

/// The ids of the pages and of what they hold, in order.
fn ids(prj: &Project) -> Vec<u64> {
    prj.pages.iter().flat_map(|pg| std::iter::once(pg.id).chain(pg.symbols.iter().map(|s| s.id)).chain(pg.wires.iter().map(|w| w.id)).chain(pg.texts.iter().map(|t| t.id))).collect()
}

/// Runs `name` on `prj` as a transaction and checks the step: no `Op::Legacy` (when `typed`),
/// undo restores the project and its ids exactly, redo makes the change again, and the
/// change set holds the keys of `touched` pages. Returns the project after the command.
fn step(plugins: &Plugins, prj: &Project, name: &str, args: serde_json::Value, typed: bool, touched: &[u64]) -> Project {
    let mut work = prj.clone();
    let mut h = History::new(&work);
    let command = plugins.command(name).unwrap();
    plugins.run_txn(command, &mut h, &mut work, EngineOrigin::Cli, true, args.as_object().unwrap()).unwrap();
    assert_ne!(&work, prj, "{name} changed nothing");
    let entry = h.log().entries().last().unwrap();
    assert_eq!(entry.txn.command, name);
    if typed {
        assert!(entry.txn.ops.iter().all(|o| matches!(o, Op::Typed(_))), "{name} produced a Legacy op: {:?}", entry.txn.ops);
    }
    let set = ChangeSet::of_ops(&entry.txn.ops);
    for &id in touched {
        assert!(set.contains(Input::Page(id)), "{name}: no key for page {id} in {set:?}");
    }
    let after = work.clone();
    h.undo(&mut work);
    assert_eq!(&work, prj, "{name}: undo");
    assert_eq!(ids(&work), ids(prj), "{name}: undo keeps the ids");
    h.redo(&mut work);
    assert_eq!(work, after, "{name}: redo");
    assert_eq!(ids(&work), ids(&after), "{name}: redo keeps the ids");
    after
}

fn setup() -> (Plugins, Project) {
    (Plugins::new(Vec::<String>::new()), demo_project())
}

#[test]
fn the_typed_table_names_commands_with_a_context_body() {
    let (p, _) = setup();
    for name in TYPED {
        assert!(p.command(name).unwrap().ctx.is_some(), "{name}");
    }
    assert!(["delete_page", "sort_pages"].iter().all(|n| TYPED.contains(n)));
    // These use `legacy_edit` for a part of what they do (devices, the section table).
    assert!(["set_page", "renumber_pages"].iter().all(|n| !TYPED.contains(n) && p.command(n).unwrap().ctx.is_some()));
}

#[test]
fn set_page_changes_its_fields_as_property_ops() {
    let (p, prj) = setup();
    let page = prj.pages[0].id;
    let name = prj.pages[0].name.clone();
    let after = step(&p, &prj, "set_page", json!({ "page": name, "name": "Renamed", "description": "d", "scale": 2.0, "document": "EFS" }), true, &[page]);
    let pg = after.pages.iter().find(|x| x.id == page).unwrap();
    assert_eq!((pg.name.as_str(), pg.description.as_str(), pg.scale), ("Renamed", "d", 2.0));
    assert_eq!(pg.designation.get("document").map(String::as_str), Some("EFS"));
}

#[test]
fn set_page_moves_the_page_into_a_section_and_before_another() {
    let (p, mut prj) = setup();
    let section = sections::add(&mut prj, 0, "Power");
    let number = sections::full_number(&prj, section);
    let (a, b) = (prj.pages[0].name.clone(), prj.pages[1].name.clone());
    let after = step(&p, &prj, "set_page", json!({ "page": b, "section": number }), true, &[prj.pages[1].id]);
    assert_eq!(after.pages.iter().find(|x| x.id == prj.pages[1].id).unwrap().section, section);
    let last = prj.pages.last().unwrap().name.clone();
    let after = step(&p, &prj, "set_page", json!({ "page": last, "before": a }), true, &[prj.pages.last().unwrap().id]);
    assert_eq!(after.pages[0].id, prj.pages.last().unwrap().id);
}

#[test]
fn set_page_reports_a_failure_and_changes_nothing() {
    let (p, prj) = setup();
    let mut work = prj.clone();
    let mut h = History::new(&work);
    let name = prj.pages[0].name.clone();
    let args = json!({ "page": name, "name": "Fine", "frame": "No such frame" });
    assert!(p.run_txn(p.command("set_page").unwrap(), &mut h, &mut work, EngineOrigin::Cli, false, args.as_object().unwrap()).is_err());
    assert_eq!(work, prj);
    assert_eq!(h.undo_steps(), 0);
}

#[test]
fn moving_the_devices_along_with_a_structure_change_is_undone_too() {
    let (p, prj) = setup();
    let name = prj.pages[0].name.clone();
    // Renaming the devices reaches beyond the pages: this step is not typed yet.
    step(&p, &prj, "set_page", json!({ "page": name, "function": "ZZ" }), false, &[prj.pages[0].id]);
}

#[test]
fn delete_page_is_a_typed_delete_that_undo_brings_back_with_its_ids() {
    let (p, prj) = setup();
    let victim = prj.pages.last().unwrap();
    let (id, name) = (victim.id, victim.name.clone());
    let after = step(&p, &prj, "delete_page", json!({ "page": name }), true, &[id]);
    assert_eq!(after.pages.len(), prj.pages.len() - 1);
    let mut work = prj.clone();
    let mut h = History::new(&work);
    p.run_txn(p.command("delete_page").unwrap(), &mut h, &mut work, EngineOrigin::Cli, true, json!({ "page": name }).as_object().unwrap()).unwrap();
    let entry = h.log().entries().last().unwrap();
    assert!(ChangeSet::of_ops(&entry.txn.ops).contains(Input::Pages));
}

#[test]
fn renumbering_the_sections_too_keeps_the_section_table_as_legacy() {
    let (p, mut prj) = setup();
    sections::add(&mut prj, 0, "Power");
    step(&p, &prj, "renumber_pages", json!({ "sections": true, "start": 7 }), false, &[]);
}

#[test]
fn renumber_pages_sets_the_names_by_property_ops() {
    let (p, prj) = setup();
    let after = step(&p, &prj, "renumber_pages", json!({ "start": 100, "step": 10 }), true, &[prj.pages[0].id, prj.pages[1].id]);
    assert!(after.pages[0].name.starts_with("100") || after.pages[0].name.contains("100"), "{}", after.pages[0].name);
}

#[test]
fn sort_pages_reorders_the_pages_keeping_their_ids() {
    let (p, mut prj) = setup();
    let last = prj.pages.len() - 1;
    prj.pages.swap(0, last);
    let after = step(&p, &prj, "sort_pages", json!({}), true, &[]);
    assert_ne!(ids(&after), ids(&prj));
    let mut h = History::new(&prj);
    let mut work = prj.clone();
    p.run_txn(p.command("sort_pages").unwrap(), &mut h, &mut work, EngineOrigin::Cli, true, &Map::new()).unwrap();
    assert!(ChangeSet::of_ops(&h.log().entries().last().unwrap().txn.ops).contains(Input::Pages));
    let mut a = ids(&after);
    let mut b = ids(&prj);
    a.sort_unstable();
    b.sort_unstable();
    assert_eq!(a, b);
}

#[test]
fn a_plain_run_still_works_for_a_context_command() {
    let (p, mut prj) = setup();
    let page = prj.pages.last().unwrap().name.clone();
    let out = p.run(p.command("delete_page").unwrap(), &mut prj, json!({ "page": page }).as_object().unwrap()).unwrap();
    assert_eq!(out["deleted"], page);
    assert!(p.run(p.command("delete_page").unwrap(), &mut prj, &Map::new()).is_err());
}

#[test]
fn a_typed_command_after_a_pending_edit_is_still_one_undo_step() {
    let (p, prj) = setup();
    let mut work = prj.clone();
    let mut h = History::new(&work);
    // An edit not committed yet: the working copy differs from the committed project.
    work.pages[0].description = "typing".into();
    let name = work.pages.last().unwrap().name.clone();
    p.run_txn(p.command("delete_page").unwrap(), &mut h, &mut work, EngineOrigin::Cli, false, json!({ "page": name }).as_object().unwrap()).unwrap();
    assert_eq!(h.undo_steps(), 1);
    assert_eq!(h.committed(), &work);
    h.undo(&mut work);
    assert_eq!(work, prj);
}
