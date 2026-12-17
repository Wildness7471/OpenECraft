//! The standards of a project (`openecraft_core::standards`): read and set the ordered list, give a
//! kind a list of its own, pin a placed object to one standard.

use crate::params::{optional, param, Args, Kind};
use crate::{Ctx, Info, Plugin, Registry};
use super::{add_ctx_commands, info, CtxSpec};
use openecraft_core::model::Project;
use openecraft_core::standards;
use openecraft_i18n::{tr_const, tr_fmt};
use serde_json::{json, Value};

pub struct StandardsPlugin;

impl Plugin for StandardsPlugin {
    fn info(&self) -> Info {
        info("standards", tr_const!("Standards"), tr_const!("The ordered list of standards of a project, the list of a kind and pinned objects"))
    }

    fn register(&self, reg: &mut Registry) -> Result<(), String> {
        add_ctx_commands(reg, CTX_COMMANDS)
    }
}

pub static CTX_COMMANDS: &[CtxSpec] = &[
    CtxSpec {
        name: "list_standards",
        help: tr_const!("Shows the standards of the project in order (General last), the lists of kinds that have their own, the pinned objects and the items taken from a standard further down the list"),
        params: &[],
        run: |ctx, _| Ok(show(ctx.project())),
    },
    CtxSpec {
        name: "set_standards",
        help: tr_const!("Sets the ordered list of standards, first match wins, General is always last; with a kind only that kind's list (empty: back to the project's list)"),
        params: &[
            param("standards", Kind::Str, tr_const!("Standards in order, separated by commas, e.g. acme,nfpa; empty takes the list away")),
            optional("kind", Kind::Str, tr_const!("A kind of library item that gets the list of its own (symbol, macro, plot_frame, title_block, …)")),
        ],
        run: set,
    },
    CtxSpec {
        name: "pin_standard",
        help: tr_const!("Pins a placed object to one standard; the pin is stored with the project, drawing and netlist do not read it yet"),
        params: &[param("id", Kind::Int, tr_const!("Id of the object")), param("standard", Kind::Str, tr_const!("The standard, general for the project's own items"))],
        run: pin,
    },
    CtxSpec {
        name: "unpin_standard",
        help: tr_const!("Takes the pin of an object away: it follows the list again"),
        params: &[param("id", Kind::Int, tr_const!("Id of the object"))],
        run: unpin,
    },
];

fn show(prj: &Project) -> Value {
    let s = &prj.standards;
    let list = |kind: &str| s.list(kind).into_iter().map(String::from).collect::<Vec<_>>();
    json!({
        "standards": list(""),
        "kinds": standards::kinds().filter(|k| s.kind_order(k).is_some()).map(|k| (k.to_string(), json!(list(k)))).collect::<serde_json::Map<_, _>>(),
        "pins": s.pins().iter().map(|(id, standard)| (id.to_string(), json!(standard))).collect::<serde_json::Map<_, _>>(),
        "items": s.items().len(),
        "lower": s.lower().iter().map(|l| json!({ "kind": l.kind, "key": l.key, "standard": l.standard, "first": l.first })).collect::<Vec<_>>(),
    })
}

fn names(text: &str) -> Vec<String> {
    text.split(',').map(str::trim).filter(|n| !n.is_empty()).map(String::from).collect()
}

fn set(ctx: &mut Ctx, a: &Args) -> Result<Value, String> {
    ctx.edit(|prj| {
        let list = names(a.req("standards"));
        match a.str("kind").map(str::trim).filter(|k| !k.is_empty()) {
            Some(kind) => prj.standards.set_kind_order(kind, (!list.is_empty()).then_some(list.as_slice()))?,
            None => prj.standards.set_order(&list)?,
        }
        Ok(show(prj))
    })
}

fn pin(ctx: &mut Ctx, a: &Args) -> Result<Value, String> {
    ctx.edit(|prj| {
        let id = a.int("id").and_then(|i| u64::try_from(i).ok()).ok_or_else(|| tr_fmt!("{} is not an object id", a.int("id").unwrap_or_default()))?;
        if !prj.pages.iter().any(|p| openecraft_core::ops::all_ids(p).contains(&id)) {
            return Err(tr_fmt!("No item with id {}", id));
        }
        prj.standards.pin(id, a.req("standard"))?;
        Ok(show(prj))
    })
}

fn unpin(ctx: &mut Ctx, a: &Args) -> Result<Value, String> {
    ctx.edit(|prj| {
        let id = a.int("id").and_then(|i| u64::try_from(i).ok()).ok_or_else(|| tr_fmt!("{} is not an object id", a.int("id").unwrap_or_default()))?;
        if prj.standards.pinned(id).is_none() {
            return Err(tr_fmt!("Object {} is not pinned", id));
        }
        prj.standards.unpin(id);
        Ok(show(prj))
    })
}

#[cfg(test)]
mod tests;
