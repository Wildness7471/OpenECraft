//! The context of a command: the project a command works on, with methods that change it
//! by typed operations and record them. A command that takes a `Ctx` (instead of a
//! `&mut Project`) never sets the pages or the devices whole: the ops it recorded are the step it
//! makes (`Plugins::run_txn`), so undo and redo keep the ids of what it created, deleted
//! and moved. The project is changed as the ops are made, so reads see the effect so far.

use std::collections::HashSet;

use crate::model::{Page, Project};

use super::object::{copy_objects, page_ops, page_props, Object, Place, TypedOp, PROJECT};
use super::op::{changed_beside_objects, EngineError, FieldValue, Op};
use super::PropRef;
use super::Value;

pub struct Ctx<'a> {
    prj: &'a mut Project,
    ops: Vec<Op>,
}

impl<'a> Ctx<'a> {
    pub fn new(prj: &'a mut Project) -> Ctx<'a> {
        Ctx { prj, ops: Vec::new() }
    }

    /// The project as the ops so far left it.
    pub fn project(&self) -> &Project {
        self.prj
    }

    /// The ops made so far.
    pub fn ops(&self) -> &[Op] {
        &self.ops
    }

    pub fn into_ops(self) -> Vec<Op> {
        self.ops
    }

    /// Applies `op` and records it.
    pub fn apply(&mut self, op: TypedOp) -> Result<(), String> {
        op.apply(self.prj).map_err(|e| e.to_string())?;
        self.ops.push(Op::Typed(op));
        Ok(())
    }

    /// Sets a property of object `id` (nothing happens when it holds the value already).
    pub fn set(&mut self, id: u64, prop: PropRef, value: Value) -> Result<(), String> {
        let op = TypedOp::set(self.prj, id, prop, value).ok_or_else(|| EngineError::Missing(id).to_string())?;
        if matches!(&op, TypedOp::SetProp { before, after, .. } if before == after) {
            return Ok(());
        }
        self.apply(op)
    }

    /// Adds `object` as the last of its kind in `parent` ([`PROJECT`] for a page).
    pub fn create(&mut self, parent: u64, object: Object) -> Result<(), String> {
        let op = TypedOp::create(self.prj, parent, object);
        self.apply(op)
    }

    /// Takes the object `id` away, with what it holds.
    pub fn delete(&mut self, id: u64) -> Result<(), String> {
        let op = TypedOp::delete(self.prj, id).ok_or_else(|| EngineError::Missing(id).to_string())?;
        self.apply(op)
    }

    /// The compatible form for the functions of the core that change a `&mut Project`
    /// (`ops`, `sections`, `numbering`, ...): `f` runs on a copy, and what it did becomes
    /// typed ops ([`diff`]) that are recorded and applied. A failing `f` changes nothing; so
    /// does a change that would set the pages, device rows or parts whole (ids that repeat): an error.
    pub fn edit<R>(&mut self, f: impl FnOnce(&mut Project) -> Result<R, String>) -> Result<R, String> {
        let mut after = self.prj.clone();
        let result = f(&mut after)?;
        let typed = diff(self.prj, &after);
        if typed.iter().any(TypedOp::is_whole_objects) {
            return Err(openecraft_i18n::tr("The change gives objects ids that repeat").into());
        }
        *self.prj = after;
        self.ops.extend(typed.into_iter().map(Op::Typed));
        Ok(result)
    }
}

/// The typed ops that turn `before` into `after`: [`project_ops`] for the pages, device rows
/// and parts, and a [`TypedOp::SetField`] for every other changed field. Where `project_ops`
/// cannot express the objects (ids that repeat), their fields are set whole
/// ([`TypedOp::is_whole_objects`]), which a typed command must not need.
pub fn diff(before: &Project, after: &Project) -> Vec<TypedOp> {
    let set = |c: super::op::Change| TypedOp::SetField { before: c.before, after: c.after };
    let mut ops = Vec::new();
    if before.pages != after.pages || before.devices != after.devices || before.parts != after.parts {
        ops = object_ops(before, after).unwrap_or_else(|| {
            let mut whole = Vec::new();
            let field = |b: FieldValue, a: FieldValue| TypedOp::SetField { before: std::sync::Arc::new(b), after: std::sync::Arc::new(a) };
            if before.pages != after.pages {
                whole.push(field(FieldValue::pages(before.pages.clone()), FieldValue::pages(after.pages.clone())));
            }
            if before.devices != after.devices {
                whole.push(field(FieldValue::devices(before.devices.clone()), FieldValue::devices(after.devices.clone())));
            }
            if before.parts != after.parts {
                whole.push(field(FieldValue::parts(before.parts.clone()), FieldValue::parts(after.parts.clone())));
            }
            whole
        });
    }
    ops.extend(changed_beside_objects(before, after).into_iter().map(set));
    ops
}

/// The typed ops that turn `before` into `after`: deletes, then the new order of the pages
/// that stay, then creates, then the changes of fields and of what stays. `None` when typed
/// ops do not express the difference (a field of the project besides its pages, device rows and parts differs,
/// ids repeat): the ops are applied to a copy of
/// `before` and must give `after` exactly.
pub fn project_ops(before: &Project, after: &Project) -> Option<Vec<TypedOp>> {
    if !changed_beside_objects(before, after).is_empty() {
        return None;
    }
    object_ops(before, after)
}

/// [`project_ops`] for the pages, device rows and parts alone: the other fields are not looked at.
fn object_ops(before: &Project, after: &Project) -> Option<Vec<TypedOp>> {
    let ids = |p: &Project| p.pages.iter().map(|pg| pg.id).collect::<Vec<_>>();
    let (a, b) = (ids(before), ids(after));
    let (in_a, in_b): (HashSet<u64>, HashSet<u64>) = (a.iter().copied().collect(), b.iter().copied().collect());
    if in_a.len() != a.len() || in_b.len() != b.len() {
        return None;
    }
    let (mut deletes, mut moves, mut creates, mut changes) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (index, pg) in before.pages.iter().enumerate().rev().filter(|(_, pg)| !in_b.contains(&pg.id)) {
        deletes.push(TypedOp::Delete { at: Place { parent: PROJECT, index }, object: Object::Page(Box::new(pg.clone())) });
    }
    let by_id: std::collections::HashMap<u64, &Page> = after.pages.iter().map(|pg| (pg.id, pg)).collect();
    for pg in &before.pages {
        let Some(now) = by_id.get(&pg.id).copied().filter(|now| *now != pg) else { continue };
        for op in page_ops(pg, now)? {
            match op {
                TypedOp::Delete { .. } => deletes.push(op),
                TypedOp::Create { .. } => creates.push(op),
                TypedOp::Reorder { .. } => moves.push(op),
                _ => changes.push(op),
            }
        }
        // The fields of the page itself: by property where all that differ have one, else the page whole (its objects as they are by then).
        let mut mid = pg.clone();
        copy_objects(now, &mut mid);
        let mut check = mid.clone();
        PropRef::PAGE.iter().for_each(|prop| _ = prop.set_page(&mut check, &prop.of_page(now)));
        if check == *now {
            changes.extend(page_props(pg, now));
        } else {
            changes.push(TypedOp::Update { object: pg.id, page: PROJECT, before: Object::Page(Box::new(mid)), after: Object::Page(Box::new(now.clone())) });
        }
    }
    // The pages that stay, brought into their new order one by one.
    let mut order: Vec<u64> = a.iter().copied().filter(|id| in_b.contains(id)).collect();
    let target: Vec<u64> = b.iter().copied().filter(|id| in_a.contains(id)).collect();
    let mut reorders = Vec::new();
    for (to, &id) in target.iter().enumerate() {
        let from = order.iter().position(|&x| x == id)?;
        if from != to {
            reorders.push(TypedOp::Reorder { object: id, parent: PROJECT, from, to });
            order.remove(from);
            order.insert(to, id);
        }
    }
    let pages: Vec<TypedOp> = after
        .pages
        .iter()
        .enumerate()
        .filter(|(_, pg)| !in_a.contains(&pg.id))
        .map(|(index, pg)| TypedOp::Create { at: Place { parent: PROJECT, index }, object: Object::Page(Box::new(pg.clone())) })
        .collect();
    let ops: Vec<TypedOp> = [deletes, reorders, moves, pages, creates, changes, super::tables::table_ops(before, after)].concat();
    // The ops touch only the objects: they are checked on a project of those alone, and of
    // the pages only the changed ones while the list of pages stays (an edit costs what it changed).
    let same_list = a == b;
    let pages = |p: &Project| -> Vec<Page> {
        if same_list {
            p.pages.iter().zip(before.pages.iter().zip(&after.pages)).filter(|(_, (x, y))| x != y).map(|(pg, _)| pg.clone()).collect()
        } else {
            p.pages.clone()
        }
    };
    let (devices, parts) = (before.devices != after.devices, before.parts != after.parts);
    let objects = |p: &Project| Project {
        pages: pages(p),
        devices: if devices { p.devices.clone() } else { Default::default() },
        parts: if parts { p.parts.clone() } else { Vec::new() },
        ..Project::default()
    };
    let mut check = objects(before);
    for op in &ops {
        op.apply(&mut check).ok()?;
    }
    let want = objects(after);
    (check.pages == want.pages && check.devices == want.devices && check.parts == want.parts).then_some(ops)
}

#[cfg(test)]
mod tests;