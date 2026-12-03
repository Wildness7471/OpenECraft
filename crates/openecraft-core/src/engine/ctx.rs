//! The context of a command: the project a command works on, with methods that change it
//! by typed operations and record them. A command that takes a `Ctx` (instead of a
//! `&mut Project`) never produces an `Op::Legacy`: the ops it recorded are the step it
//! makes (`Plugins::run_txn`), so undo and redo keep the ids of what it created, deleted
//! and moved. The project is changed as the ops are made, so reads see the effect so far.

use std::collections::HashSet;

use crate::model::Project;

use super::object::{page_ops, page_props, Object, Place, TypedOp, PROJECT};
use super::op::{EngineError, Op, Patch};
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
    /// (`ops`, `sections`, `numbering`, ...): `f` runs on a copy, and what it did to the
    /// pages and what they hold becomes typed ops ([`project_ops`]) that are recorded and
    /// applied. A failing `f` changes nothing; so does a change that typed ops do not
    /// express (the fields of the project besides its pages, device rows, parts and [`FIELD_OPS`]): that is an error, never a
    /// silent `Legacy` op, so a command that needs it uses [`Ctx::legacy_edit`] until ops
    /// of its own exist.
    pub fn edit<R>(&mut self, f: impl FnOnce(&mut Project) -> Result<R, String>) -> Result<R, String> {
        let mut after = self.prj.clone();
        let result = f(&mut after)?;
        let (typed, rest) = split(self.prj, &after);
        if rest.is_some() {
            return Err(openecraft_i18n::tr("The change is not expressed by typed operations yet").into());
        }
        *self.prj = after;
        self.ops.extend(typed.into_iter().map(Op::Typed));
        Ok(result)
    }

    /// Like [`Ctx::edit`], recording what typed ops do not express as one `Op::Legacy`
    /// (found by comparison, as before). A command that uses it is not typed: it must not
    /// be listed in `openecraft_api::builtin::TYPED`, and the write guard counts every call.
    pub fn legacy_edit<R>(&mut self, f: impl FnOnce(&mut Project) -> Result<R, String>) -> Result<R, String> {
        let mut after = self.prj.clone();
        let result = f(&mut after)?;
        let (typed, rest) = split(self.prj, &after);
        *self.prj = after;
        self.ops.extend(rest.into_iter().map(|p| Op::Legacy(Box::new(p))));
        self.ops.extend(typed.into_iter().map(Op::Typed));
        Ok(result)
    }
}

/// The project fields (besides the pages, device rows and parts) that [`TypedOp::SetField`]
/// stands for in a command's `edit`: the section table, the settings of cross references,
/// the structure management, the counter of new ids (sections take theirs from it), the cable table, the
/// device ids, the user symbols, the wire settings, the property values and definitions, the panel
/// layout and the terminal strips (the drawing commands), the wire numbering, the labeling settings,
/// the wiring and mounting marks (the wiring commands), the potentials with the wire defaults and colours, the project languages,
/// the template definition, the check settings, the integration profiles, the pre-planning and the report blocks, the electrical,
/// field and grid data, the inspection, the harnesses and the PLC cards (renames of devices), the configurator, and the model
/// options, the macro property setting and the subprojects (the management commands), the fluid settings and PCT loops, the
/// forms and page templates, the PLC hardware and the project info (the cover logo).
pub const FIELD_OPS: &[&str] = &[
    "sections", "xref", "structures", "next_id", "cables", "device_ids", "symbols", "wire_settings", "property_rows", "property_db", "layout", "strips",
    "wire_numbering", "marking", "wiring_marks", "mounting_marks", "potentials", "wire_defaults", "wire_colors", "languages", "template", "check_settings", "integration",
    "preplanning", "report_blocks", "electrical", "field", "grid", "inspection", "harnesses", "plc_cards", "configuration", "model_options",
    "accept_properties_from_macros", "subprojects", "fluid", "pct_loops", "forms", "page_templates", "plc", "info",
];

/// What turns `before` into `after`: typed ops for the pages, device rows and parts where
/// they express it and for the fields of [`FIELD_OPS`], and a patch of the rest (all of it
/// when the pages cannot be expressed).
fn split(before: &Project, after: &Project) -> (Vec<TypedOp>, Option<Patch>) {
    let mut pages_only = before.clone();
    pages_only.pages.clone_from(&after.pages);
    pages_only.devices.clone_from(&after.devices);
    pages_only.parts.clone_from(&after.parts);
    let Some(mut typed) = project_ops(before, &pages_only) else { return (Vec::new(), Patch::between(before, after)) };
    let changes = Patch::between(&pages_only, after).map(|p| p.changes).unwrap_or_default();
    let (fields, rest): (Vec<_>, Vec<_>) = changes.into_iter().partition(|c| FIELD_OPS.contains(&c.field()));
    typed.extend(fields.into_iter().map(|c| TypedOp::SetField { before: c.before, after: c.after }));
    (typed, (!rest.is_empty()).then_some(Patch { changes: rest }))
}

/// The typed ops that turn `before` into `after`: deletes, then the new order of the pages
/// that stay, then creates, then the changes of fields and of what stays. `None` when typed
/// ops do not express the difference (a field of the project besides its pages, device rows and parts differs,
/// objects of a kind changed their order, ids repeat): the ops are applied to a copy of
/// `before` and must give `after` exactly.
pub fn project_ops(before: &Project, after: &Project) -> Option<Vec<TypedOp>> {
    let ids = |p: &Project| p.pages.iter().map(|pg| pg.id).collect::<Vec<_>>();
    let (a, b) = (ids(before), ids(after));
    let (in_a, in_b): (HashSet<u64>, HashSet<u64>) = (a.iter().copied().collect(), b.iter().copied().collect());
    if in_a.len() != a.len() || in_b.len() != b.len() {
        return None;
    }
    let (mut deletes, mut creates, mut changes) = (Vec::new(), Vec::new(), Vec::new());
    for (index, pg) in before.pages.iter().enumerate().rev().filter(|(_, pg)| !in_b.contains(&pg.id)) {
        deletes.push(TypedOp::Delete { at: Place { parent: PROJECT, index }, object: Object::Page(Box::new(pg.clone())) });
    }
    for pg in &before.pages {
        let Some(now) = after.pages.iter().find(|x| x.id == pg.id) else { continue };
        for op in page_ops(pg, now)? {
            match op {
                TypedOp::Delete { .. } => deletes.push(op),
                TypedOp::Create { .. } => creates.push(op),
                _ => changes.push(op),
            }
        }
        changes.extend(page_props(pg, now));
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
    let ops: Vec<TypedOp> = [deletes, reorders, pages, creates, changes, super::tables::table_ops(before, after)].concat();
    let mut check = before.clone();
    for op in &ops {
        op.apply(&mut check).ok()?;
    }
    (check == *after).then_some(ops)
}

#[cfg(test)]
mod tests;