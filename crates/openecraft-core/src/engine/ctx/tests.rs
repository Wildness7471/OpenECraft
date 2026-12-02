use super::*;
use crate::engine::{ClientId, Engine, Origin, Txn};
use crate::model::{Page, PageKind};
use crate::testkit::Kit;

/// A project of three pages, the first with two symbols.
fn project() -> Project {
    let mut k = Kit::new();
    k.sym("cb1", 20.0, 40.0, "-F1", "");
    k.sym("cb1", 60.0, 40.0, "-F2", "");
    crate::ops::add_page(&mut k.prj, PageKind::Schematic, 1);
    crate::ops::add_page(&mut k.prj, PageKind::Schematic, 1);
    k.prj
}

fn apply_all(prj: &Project, ops: &[TypedOp]) -> Project {
    let mut p = prj.clone();
    ops.iter().for_each(|o| o.apply(&mut p).unwrap());
    p
}

#[test]
fn the_ops_of_a_page_list_change_turn_before_into_after() {
    let before = project();
    let mut after = before.clone();
    after.pages.swap(0, 2);
    after.pages[1].name = "Middle".into();
    after.pages[1].section = 7;
    let gone = after.pages.remove(2);
    let ops = project_ops(&before, &after).unwrap();
    assert!(ops.iter().any(|o| matches!(o, TypedOp::Delete { object: Object::Page(p), .. } if p.id == gone.id)));
    assert!(ops.iter().any(|o| matches!(o, TypedOp::SetProp { prop: PropRef::PageName, .. })));
    assert_eq!(apply_all(&before, &ops), after);
    // The inverse ops bring everything back.
    let back: Vec<TypedOp> = ops.iter().rev().map(TypedOp::inverse).collect();
    assert_eq!(apply_all(&after, &back), before);
}

#[test]
fn a_new_page_and_a_reorder_become_creates_and_reorders() {
    let before = project();
    let mut after = before.clone();
    after.pages.reverse();
    // The counter of ids is a field besides the pages, so it stays.
    let id = before.next_id + 500;
    after.pages.insert(1, Page { id, name: "New".into(), ..Default::default() });
    let ops = project_ops(&before, &after).unwrap();
    assert!(ops.iter().any(|o| matches!(o, TypedOp::Reorder { .. })));
    assert!(ops.iter().any(|o| matches!(o, TypedOp::Create { object: Object::Page(p), .. } if p.id == id)));
    assert_eq!(apply_all(&before, &ops), after);
}

#[test]
fn a_change_besides_the_pages_is_not_expressed() {
    let before = project();
    let mut after = before.clone();
    after.next_id += 1;
    assert!(project_ops(&before, &after).is_none());
    after.next_id -= 1;
    after.pages[0].kind = PageKind::Cover;
    assert!(project_ops(&before, &after).is_none(), "the kind of a page has no property yet");
}

#[test]
fn edit_records_typed_ops_and_refuses_what_they_do_not_express() {
    let mut prj = project();
    let before = prj.clone();
    let mut ctx = Ctx::new(&mut prj);
    ctx.edit(|p| {
        p.pages[1].description = "d".into();
        Ok(())
    })
    .unwrap();
    assert!(ctx
        .edit(|p| {
            p.wire_colors = !p.wire_colors;
            Ok(())
        })
        .is_err());
    assert!(ctx.edit(|p| -> Result<(), String> { p.pages.clear(); Err("no".into()) }).is_err());
    let ops = ctx.into_ops();
    assert_eq!(ops.len(), 1);
    assert!(matches!(&ops[0], Op::Typed(TypedOp::SetProp { prop: PropRef::PageDescription, .. })));
    assert_eq!(prj.pages[1].description, "d");
    assert_eq!(prj.wire_colors, before.wire_colors, "a refused change leaves the project as it was");
}

#[test]
fn legacy_edit_keeps_the_rest_as_one_legacy_op() {
    let mut prj = project();
    let before = prj.clone();
    let mut ctx = Ctx::new(&mut prj);
    ctx.legacy_edit(|p| {
        p.pages[0].name = "A".into();
        p.wire_colors = !p.wire_colors;
        Ok(())
    })
    .unwrap();
    let ops = ctx.into_ops();
    assert_eq!(ops.iter().filter(|o| matches!(o, Op::Legacy(_))).count(), 1);
    assert_eq!(ops.iter().filter(|o| matches!(o, Op::Typed(_))).count(), 1);
    // The engine applies them to the old project and gets the new one, and undoes them.
    let mut e = Engine::new(before.clone());
    let txn = Txn::new(ClientId::default(), Origin::Cli, "x", 0, ops);
    e.apply(txn).unwrap();
    assert_eq!(*e.project(), prj);
    e.undo(ClientId::default(), 1).unwrap();
    assert_eq!(*e.project(), before);
}

#[test]
#[should_panic(expected = "is typed but produced a Legacy op")]
fn a_typed_command_that_needs_legacy_edit_panics_in_debug_builds() {
    let mut prj = project();
    let before = prj.clone();
    let mut ctx = Ctx::new(&mut prj);
    ctx.legacy_edit(|p| {
        p.wire_colors = !p.wire_colors;
        Ok(())
    })
    .unwrap();
    let txn = Txn::new(ClientId::default(), Origin::Cli, "typed_one", 0, ctx.into_ops());
    let mut e = Engine::new(before).with_typed(&["typed_one"]);
    let _ = e.apply_over(txn, &prj);
}

#[test]
fn set_create_and_delete_apply_to_the_project_and_record_ops() {
    let mut prj = project();
    let (page, other) = (prj.pages[0].id, prj.pages[1].id);
    let mut ctx = Ctx::new(&mut prj);
    ctx.set(page, PropRef::PageName, Value::Text("N".into())).unwrap();
    // The same value again makes no op.
    ctx.set(page, PropRef::PageName, Value::Text("N".into())).unwrap();
    assert_eq!(ctx.ops().len(), 1);
    ctx.delete(other).unwrap();
    assert!(ctx.delete(other).is_err());
    assert!(ctx.set(other, PropRef::PageName, Value::Text("x".into())).is_err());
    let id = ctx.project().next_id + 1000;
    ctx.create(PROJECT, Object::Page(Box::new(Page { id, ..Default::default() }))).unwrap();
    assert_eq!(ctx.ops().len(), 3);
    assert_eq!((prj.pages[0].name.as_str(), prj.pages.len(), prj.pages.last().unwrap().id), ("N", 3, id));
}

#[test]
fn a_field_op_sets_the_field_checks_the_old_value_and_inverts() {
    use crate::engine::FieldValue;
    use std::sync::Arc;
    let before = project();
    let mut after = before.clone();
    after.xref.prefix = "#".into();
    let op = TypedOp::SetField { before: Arc::new(FieldValue::xref(before.xref.clone())), after: Arc::new(FieldValue::xref(after.xref.clone())) };
    let mut p = before.clone();
    op.apply(&mut p).unwrap();
    assert_eq!(p, after);
    assert!(op.apply(&mut p).is_err(), "the old value is not there any more");
    op.inverse().apply(&mut p).unwrap();
    assert_eq!(p, before);
    let mismatch = TypedOp::SetField { before: Arc::new(FieldValue::xref(before.xref.clone())), after: Arc::new(FieldValue::wire_colors(true)) };
    assert!(mismatch.apply(&mut p).is_err());
}

#[test]
fn edit_turns_the_listed_fields_into_field_ops_and_refuses_the_others() {
    let mut prj = project();
    let mut ctx = Ctx::new(&mut prj);
    ctx.edit(|p| {
        p.xref.prefix = "#".into();
        p.pages[0].name = "First".into();
        Ok(())
    })
    .unwrap();
    assert!(ctx.ops().iter().all(|o| matches!(o, Op::Typed(_))));
    assert!(ctx.ops().iter().any(|o| matches!(o, Op::Typed(TypedOp::SetField { .. }))));
    assert!(ctx.edit(|p| {
        p.wire_colors = !p.wire_colors;
        Ok(())
    })
    .is_err());
    assert_eq!(ctx.project().xref.prefix, "#");
}
