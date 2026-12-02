//! Every field of the project that holds the tag of a device or cable, a connection
//! point (`tag:pin`) or the key of a wire or route made of them (roadmap 2.2a).
//!
//! [`visit`] is the one list of them: a rename ([`renamer`], used by
//! [`crate::ops::rename_device`]) and the tests that look for a tag left behind both go
//! through it, so a new field is added in one place. Maps keyed by tag are visited by
//! their keys too. A field that holds a tag on purpose as text, or looks like one and is
//! not, is named in `tests.rs` (`NOT_VISITED`); a new `tag: String` style field of
//! `model/` that is neither visited nor named there fails a test.
//!
//! Not visited: the page structure (`Page::function` …, structure boxes, work areas and
//! the defined identifiers, see [`super::rename`]), further designations and the
//! structure of the property rows.

use crate::model::options::Item;
use crate::model::{Project, SymbolInst};

/// What a visited text holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The tag of a device (also the tag of a function of a device).
    Device,
    /// The tag of a cable or a harness; a device rename leaves it, a cable rename
    /// ([`crate::ops::rename_cable`]) and [`super::rename`] move it.
    Cable,
    /// A device tag or a connection point `tag:pin`.
    Pin,
    /// The key of a route: a wire `a|b` with two connection points, a tube
    /// `hose:a|b`, a cable its tag.
    Route,
}

/// Calls `f` with every text of the project that names a device, a cable, a connection
/// point or a route, and with every key of a map by tag (the map is built again with
/// the changed keys; an entry that already exists under the new key stays).
pub fn visit(prj: &mut Project, f: &mut dyn FnMut(Kind, &mut String)) {
    for pg in &mut prj.pages {
        symbols(&mut pg.symbols, f);
        for w in &mut pg.wires {
            f(Kind::Cable, &mut w.cable);
        }
        for c in &mut pg.conn_defs {
            f(Kind::Cable, &mut c.cable);
        }
        for c in &mut pg.cable_defs {
            f(Kind::Cable, &mut c.cable);
        }
    }
    for p in prj.model_options.options.iter_mut().flat_map(|o| o.parked.iter_mut()) {
        match &mut p.item {
            Item::Symbol(s) => symbols(std::slice::from_mut(s.as_mut()), f),
            Item::Page(pg) => {
                symbols(&mut pg.symbols, f);
                for w in &mut pg.wires {
                    f(Kind::Cable, &mut w.cable);
                }
                for c in &mut pg.conn_defs {
                    f(Kind::Cable, &mut c.cable);
                }
                for c in &mut pg.cable_defs {
                    f(Kind::Cable, &mut c.cable);
                }
            }
            Item::Wire(w) => f(Kind::Cable, &mut w.cable),
            Item::ConnDef(c) => f(Kind::Cable, &mut c.cable),
            Item::CableDef(c) => f(Kind::Cable, &mut c.cable),
            _ => {}
        }
    }
    for c in &mut prj.cables {
        f(Kind::Cable, &mut c.tag);
    }
    for h in &mut prj.harnesses {
        f(Kind::Cable, &mut h.tag);
        for c in &mut h.connections {
            for end in c.iter_mut() {
                f(Kind::Pin, end);
            }
        }
        for e in &mut h.ends {
            f(Kind::Device, &mut e.device);
        }
    }
    rekey(&mut prj.devices, Kind::Device, f, |_, _| {});
    rekey(&mut prj.strips, Kind::Device, f, |_, _| {});
    rekey(&mut prj.plugs, Kind::Device, f, |_, _| {});
    rekey(&mut prj.plc_cards, Kind::Device, f, |_, _| {});
    rekey(&mut prj.device_ids, Kind::Device, f, |_, _| {});
    for d in prj.devices.values_mut() {
        if let Some(v) = d.values.get_mut("device.material_owner") {
            f(Kind::Device, v);
        }
    }
    for e in &mut prj.layout.enclosures {
        f(Kind::Device, &mut e.device_tag);
        f(Kind::Device, &mut e.owner_device);
        for it in &mut e.items {
            f(Kind::Device, &mut it.tag);
            f(Kind::Device, &mut it.owner_device);
        }
    }
    for t in &mut prj.layout.terminations {
        f(Kind::Pin, &mut t.at);
        f(Kind::Pin, &mut t.to);
    }
    for r in &mut prj.layout.frozen {
        f(Kind::Route, &mut r.key);
    }
    for r in &mut prj.layout.controls {
        f(Kind::Route, &mut r.key);
    }
    rekey(&mut prj.layout.laying, Kind::Route, f, |_, _| {});
    for a in &mut prj.layout.plot.solar {
        f(Kind::Device, &mut a.device);
        f(Kind::Device, &mut a.earthing);
        f(Kind::Device, &mut a.combiner);
    }
    for m in &mut prj.wiring_marks {
        f(Kind::Pin, &mut m.from);
        f(Kind::Pin, &mut m.to);
    }
    for r in &mut prj.inspection.results {
        f(Kind::Device, &mut r.circuit);
    }
    for s in &mut prj.inspection.sources {
        f(Kind::Device, &mut s.device);
    }
    for s in &mut prj.plc.stations {
        f(Kind::Device, &mut s.tag);
    }
    for c in &mut prj.plc.connections {
        f(Kind::Cable, &mut c.cable);
    }
    for g in &mut prj.fluid.groups {
        f(Kind::Device, &mut g.tag);
        g.members.iter_mut().for_each(|t| f(Kind::Device, t));
    }
    rekey(&mut prj.fluid.links, Kind::Device, f, |kept, moved| kept.extend(moved));
    for t in prj.fluid.links.values_mut().flatten() {
        f(Kind::Device, t);
    }
    for p in &mut prj.field.places {
        f(Kind::Device, &mut p.tag);
    }
    for b in &mut prj.field.bonds {
        f(Kind::Device, &mut b.a);
        f(Kind::Device, &mut b.b);
    }
    for a in &mut prj.field.accessories {
        f(Kind::Cable, &mut a.cable);
        f(Kind::Device, &mut a.at);
    }
    for r in &mut prj.field.routes {
        f(Kind::Cable, &mut r.cable);
    }
    for l in &mut prj.pct_loops {
        l.devices.iter_mut().for_each(|t| f(Kind::Device, t));
    }
    for s in prj.electrical.safety.iter_mut().flat_map(|x| x.subsystems.iter_mut()) {
        s.devices.iter_mut().for_each(|t| f(Kind::Device, t));
        s.channel2.iter_mut().for_each(|t| f(Kind::Device, t));
    }
    for r in &mut prj.review.requests {
        r.devices.iter_mut().for_each(|t| f(Kind::Device, t));
    }
}

fn symbols(list: &mut [SymbolInst], f: &mut dyn FnMut(Kind, &mut String)) {
    for s in list {
        let cable = s.values.get("function.cable").is_some_and(|v| *v == s.tag);
        f(if cable { Kind::Cable } else { Kind::Device }, &mut s.tag);
        if let Some(v) = s.values.get_mut("function.cable") {
            f(Kind::Cable, v);
        }
    }
}

/// Builds a map again with the keys `f` changes. An entry under a key that exists
/// already (an unchanged one) stays; `merge` joins the moved value into it otherwise
/// the moved one is dropped.
fn rekey<V>(map: &mut std::collections::BTreeMap<String, V>, kind: Kind, f: &mut dyn FnMut(Kind, &mut String), merge: impl Fn(&mut V, V)) {
    let mut moved = Vec::new();
    for key in map.keys().cloned().collect::<Vec<_>>() {
        let mut to = key.clone();
        f(kind, &mut to);
        if to != key {
            if let Some(v) = map.remove(&key) {
                moved.push((to, v));
            }
        }
    }
    for (to, v) in moved {
        match map.get_mut(&to) {
            Some(kept) => merge(kept, v),
            None => {
                map.insert(to, v);
            }
        }
    }
}

/// Every text [`visit`] reaches, with its kind.
pub fn texts(prj: &Project) -> Vec<(Kind, String)> {
    let mut copy = prj.clone();
    let mut all = Vec::new();
    visit(&mut copy, &mut |k, s| all.push((k, s.clone())));
    all
}

/// `tag` or `tag:pin` with `old` as the tag renamed to `new`.
pub fn rename_pin(s: &mut String, old: &str, new: &str) {
    if s == old {
        *s = new.to_string();
    } else if let Some(pin) = s.strip_prefix(old).and_then(|r| r.strip_prefix(':')) {
        *s = format!("{new}:{pin}");
    }
}

/// A route key (`a|b`, `hose:a|b`, a tag) with `old` renamed to `new` in its ends.
pub fn rename_route(s: &mut String, old: &str, new: &str) {
    let (prefix, ends) = match s.strip_prefix("hose:") {
        Some(rest) => ("hose:", rest),
        None => ("", s.as_str()),
    };
    let renamed: Vec<String> = ends
        .split('|')
        .map(|end| {
            let mut end = end.to_string();
            rename_pin(&mut end, old, new);
            end
        })
        .collect();
    *s = format!("{prefix}{}", renamed.join("|"));
}

/// What [`visit`] does to rename the device `old` to `new`: the cable and harness tags
/// stay. The caller keeps the order of the harness connections
/// ([`crate::harness::key`]) and gives the request records that named the device a new
/// revision.
pub fn renamer<'a>(old: &'a str, new: &'a str) -> impl FnMut(Kind, &mut String) + 'a {
    move |kind, s| match kind {
        Kind::Device => {
            if s == old {
                *s = new.to_string();
            }
        }
        Kind::Pin => rename_pin(s, old, new),
        Kind::Route => rename_route(s, old, new),
        Kind::Cable => {}
    }
}

#[cfg(test)]
mod tests;
