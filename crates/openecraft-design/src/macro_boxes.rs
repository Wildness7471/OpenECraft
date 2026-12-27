//! Macro boxes (in the spirit of EPLAN's macro boxes and "update macros"): a window
//! macro placed on a page remembers its macro, variant, placeholder values and items.
//! When the macro changes in the library, the placed copies are updated (their items
//! replaced by the new content at the same place); a box edited on the page can be
//! saved back into the library.

use crate::engine::PROJECT;
use crate::geom::{p, R};
use crate::macro_class::MacroClassExt;
use crate::macros::{Macro, MacroExt, MacroLibrary, MacroRepresentation};
use crate::model::macro_class::Values;
use crate::model::{Page, Project};
use crate::ops::{self, Clip};
use crate::routing;
use crate::symlib::library_key;
pub use crate::model::macro_box::MacroBox;
use std::collections::{BTreeMap, BTreeSet};

/// FNV-1a fingerprint of a macro's content (its clip as JSON).
pub fn fingerprint(clip: &Clip) -> u64 {
    hash(&serde_json::to_string(clip).unwrap_or_default())
}

fn hash(json: &str) -> u64 {
    json.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

/// The fingerprint of what a box of `m` depends on: its items and, for one with parameters,
/// those too with all its variants and the drawing of the further type asked for.
fn source(m: &Macro) -> u64 {
    if !m.is_class() {
        return fingerprint(&m.clip);
    }
    let whole = (&m.clip, &m.variant, &m.variants, &m.parameters, &m.bindings, &m.combinations, &m.children, m.further());
    hash(&serde_json::to_string(&whole).unwrap_or_default())
}

/// The macro of a box from the library, else the one the project keeps (its variant and representation type if it has them).
fn library_macro(prj: &Project, lib: &MacroLibrary, b: &MacroBox) -> Option<Macro> {
    let m = lib.get(&b.name).or_else(|| crate::macros::kept(prj, &b.name))?;
    let m = if b.variant.is_empty() { m.clone() } else { m.with_variant(&b.variant)? };
    if b.representation.is_empty() { Some(m) } else { m.as_representation(&b.representation) }
}

/// Places a window macro at `at` on a page, records the box and draws the automatic
/// connections of its items ([`connect`]); returns the ids of the placed items. Refused for
/// values the macro does not take ([`MacroClassExt::placed`]).
pub fn place(prj: &mut Project, page_i: usize, m: &Macro, values: &BTreeMap<String, String>, at: crate::geom::P) -> Result<BTreeSet<u64>, String> {
    let clip = m.placed(prj, values)?.clip;
    crate::macros::import_properties(prj, m, false);
    let ids = ops::paste(prj, page_i, &clip, at);
    let id = record(prj, page_i, m, values, &ids);
    connect(prj, page_i, id, m, &ids, false);
    Ok(ids)
}

/// Draws the automatic connections between the items `ids` placed from `m` when it has
/// them ([`Macro::autoconnect`]) and adds the wires to its box `id`; with `page`, the
/// connection points still free are then also connected with the rest of the page (those
/// wires are not part of the box). Returns the number of wires drawn.
pub fn connect(prj: &mut Project, page_i: usize, id: u64, m: &Macro, ids: &BTreeSet<u64>, page: bool) -> usize {
    if !m.autoconnect {
        return 0;
    }
    let own = routing::apply_autoconnect_to(prj, page_i, ids, Some(ids));
    let n = own.len();
    if let Some(b) = prj.pages[page_i].macro_boxes.iter_mut().find(|b| b.id == id) {
        b.items.extend(own);
    }
    n + if page { routing::apply_autoconnect(prj, page_i, ids) } else { 0 }
}

/// Records a box for items placed from a macro, which the project keeps if it has parameters
/// ([`crate::macros::keep`]).
pub fn record(prj: &mut Project, page_i: usize, m: &Macro, values: &BTreeMap<String, String>, ids: &BTreeSet<u64>) -> u64 {
    let id = prj.new_id();
    let (variant, representation) = if m.is_class() { (&m.wanted, &m.shown) } else { (&m.variant, &m.representation) };
    prj.pages[page_i].macro_boxes.push(MacroBox { id, items: ids.iter().copied().collect(), name: m.name.clone(), variant: variant.clone(), representation: representation.clone(), values: given(m, values), source: source(m) });
    crate::macros::keep(prj, m);
    id
}

/// What a box of `m` keeps of `values`: of a macro with parameters the values given, not those that follow; a blank
/// parameter is none given. A blank placeholder stays, or its name would be shown.
fn given(m: &Macro, values: &Values) -> Values {
    let mut values = values.clone();
    if m.is_class() {
        let parameters = m.parameter_list();
        values.retain(|k, v| !v.trim().is_empty() || !parameters.iter().any(|p| p.name == *k));
    }
    values
}

/// Items of a box that still exist.
pub fn live_items(page: &Page, b: &MacroBox) -> BTreeSet<u64> {
    let all: BTreeSet<u64> = ops::all_ids(page).into_iter().collect();
    b.items.iter().copied().filter(|i| all.contains(i)).collect()
}

/// The area of a box on its page (its items' bounds); `None` once all items are gone.
pub fn bounds(prj: &Project, page_i: usize, b: &MacroBox) -> Option<R> {
    let symbols = prj.symbol_table();
    let page = &prj.pages[page_i];
    let mut r: Option<R> = None;
    for id in live_items(page, b) {
        if let Some(ib) = ops::item_bounds(&symbols, page, id) {
            r = Some(match r {
                Some(r) => R { min: p(r.min.x.min(ib.min.x), r.min.y.min(ib.min.y)), max: p(r.max.x.max(ib.max.x), r.max.y.max(ib.max.y)) },
                None => ib,
            });
        }
    }
    r
}

/// The boxes of the project: (page index, box).
pub fn all(prj: &Project) -> Vec<(usize, &MacroBox)> {
    prj.pages.iter().enumerate().flat_map(|(i, pg)| pg.macro_boxes.iter().map(move |b| (i, b))).collect()
}

/// State of a box against the library, and against the macro the project keeps where the library has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Current,
    /// The macro changed in the library.
    Outdated,
    /// The macro is neither in the library nor kept in the project.
    Missing,
}

pub fn state(prj: &Project, lib: &MacroLibrary, b: &MacroBox) -> State {
    match library_macro(prj, lib, b) {
        None => State::Missing,
        Some(m) if source(&m) != b.source => State::Outdated,
        Some(_) => State::Current,
    }
}

/// What an update did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Updated {
    pub updated: usize,
    /// Boxes on released pages (not changed).
    pub locked: usize,
    /// Boxes on pages another user of a shared project has locked (not changed).
    pub held: usize,
    pub missing: Vec<String>,
    /// Why boxes were left as they are: their macro does not take their values any more.
    pub refused: Vec<String>,
    /// Names of the pages whose boxes were updated, in page order.
    pub pages: Vec<String>,
}

/// Files the row of the tag `from` under `to`, unless `to` has one.
fn give_back<T: Clone>(rows: &mut crate::model::by_device::ByDevice<T>, from: &str, to: &str) {
    if let Some(row) = rows.remove(from) {
        rows.entry(to.to_string()).or_insert(row);
    }
}

/// Replaces the items of every outdated box by the macro's new content (placeholders
/// filled with the box's values) at the top left corner of its old area. The project keeps the
/// new macro if it has parameters.
pub fn update(prj: &mut Project, lib: &MacroLibrary) -> Updated {
    update_macro(prj, lib, None)
}

/// [`update`] for the boxes of the macro `name` only (`None`: of every macro).
pub fn update_macro(prj: &mut Project, lib: &MacroLibrary, name: Option<&str>) -> Updated {
    update_except(prj, lib, name, &BTreeSet::new())
}

/// [`update_macro`] leaving the boxes `held` as they are (their ids, or those of whole pages: locked by another
/// user of a shared project), counted in [`Updated::held`]. With [`PROJECT`] among them the project does not take
/// anew a macro whose boxes are all current.
pub fn update_except(prj: &mut Project, lib: &MacroLibrary, name: Option<&str>, held: &BTreeSet<u64>) -> Updated {
    let mut res = Updated::default();
    let todo: Vec<(usize, u64)> =
        all(prj).into_iter().filter(|(_, b)| name.is_none_or(|n| b.name == n) && state(prj, lib, b) != State::Current).map(|(i, b)| (i, b.id)).collect();
    for (pi, id) in todo {
        let Some(b) = prj.pages[pi].macro_boxes.iter().find(|b| b.id == id).cloned() else { continue };
        let Some(m) = library_macro(prj, lib, &b) else {
            if !res.missing.contains(&b.name) {
                res.missing.push(b.name.clone());
            }
            continue;
        };
        if !prj.pages[pi].is_editable() {
            res.locked += 1;
            continue;
        }
        if held.contains(&prj.pages[pi].id) || held.contains(&id) {
            res.held += 1;
            continue;
        }
        if let Err(e) = update_box(prj, pi, &b, &m, held) {
            if !res.refused.contains(&e) {
                res.refused.push(e);
            }
            continue;
        }
        res.updated += 1;
        if !res.pages.contains(&prj.pages[pi].name) {
            res.pages.push(prj.pages[pi].name.clone());
        }
    }
    // The project also takes a macro whose boxes are all current: a page macro leaves none, and presets
    // and descriptions change no box.
    if held.contains(&PROJECT) {
        return res;
    }
    for m in lib.macros.iter().filter(|m| name.is_none_or(|n| m.name == n) && crate::macros::kept(prj, &m.name).is_some()).collect::<Vec<_>>() {
        if all(prj).iter().all(|(_, b)| b.name != m.name || state(prj, lib, b) == State::Current) {
            crate::macros::keep(prj, m);
        }
    }
    res
}

/// What the update of the outdated box `b` on the page `page` alone makes of the project; none without its macro or when
/// that refuses the values of the box.
pub fn updated(prj: &Project, lib: &MacroLibrary, page: usize, b: &MacroBox) -> Option<Project> {
    let mut next = prj.clone();
    update_box(&mut next, page, b, &library_macro(prj, lib, b)?, &BTreeSet::new()).ok()?;
    Some(next)
}

/// Replaces the items of the box `b` on the page `pi` by the content of its macro `m`; the pages `held` keep their
/// symbols. Nothing changes when the macro does not take the values of the box.
fn update_box(prj: &mut Project, pi: usize, b: &MacroBox, m: &Macro, held: &BTreeSet<u64>) -> Result<(), String> {
    let content = m.placed(prj, &b.values)?;
    let clip = &content.clip;
    let old = live_items(&prj.pages[pi], b);
    // Measured like paste places a clip (insertion points, not drawn extents), or
    // every update would move the content.
    let placed = ops::copy(&prj.pages[pi], &old).bounds();
    let at = if placed.is_valid() { placed.min } else { clip.bounds().min };
    // Device tags (renamed when placed) and hidden ids of the old symbols by symbol and place.
    let old_tags: Vec<(String, crate::geom::P, String, u64)> =
        prj.pages[pi].symbols.iter().filter(|s| old.contains(&s.id) && !s.tag.is_empty()).map(|s| (s.sym.clone(), s.pos - at, s.tag.clone(), s.id)).collect();
    let auxiliary: std::collections::BTreeSet<u64> = prj.pages[pi].symbols.iter().filter(|s| old.contains(&s.id) && s.auxiliary).map(|s| s.id).collect();
    ops::delete(&mut prj.pages[pi], &old);
    let numbering = prj.numbering.clone();
    let known: BTreeSet<String> = prj.unplaced_tags().map(String::from).collect();
    let ids = ops::paste(prj, pi, clip, at);
    let mut new = std::collections::BTreeMap::new();
    let mut back = BTreeMap::new();
    // The values of a macro with parameters change the inputs of its symbols, which stay the same ones.
    let same = |a: &str, b: &str| a == b || (m.is_class() && library_key(a) == library_key(b));
    for s in prj.pages[pi].symbols.iter_mut().filter(|s| ids.contains(&s.id) && !s.tag.is_empty()) {
        let rel = s.pos - at;
        if let Some((_, _, tag, old)) = old_tags.iter().find(|(sym, q, ..)| same(sym, &s.sym) && (q.x - rel.x).abs() < 1.0 && (q.y - rel.y).abs() < 1.0) {
            back.entry(s.tag.clone()).or_insert_with(|| tag.clone());
            s.set_tag(tag.clone());
            new.insert(*old, s.id);
        }
    }
    // A symbol the library added or moved belongs to the device it was pasted with.
    for s in prj.pages[pi].symbols.iter_mut().filter(|s| ids.contains(&s.id) && !new.values().any(|id| *id == s.id)) {
        if let Some(tag) = back.get(&s.tag) {
            s.set_tag(tag.clone());
        }
    }
    // The data of the macro the paste filed under the new tag goes with it: a device that has its own keeps that.
    let placed = prj.all_tags();
    back.retain(|from, to| from != to && !known.contains(from) && !placed.contains(from));
    if !back.is_empty() {
        for (from, to) in &back {
            give_back(&mut prj.devices, from, to);
            give_back(&mut prj.strips, from, to);
            give_back(&mut prj.plugs, from, to);
            give_back(&mut prj.plc_cards, from, to);
        }
        for owner in prj.devices.values_mut().filter(|d| d.values.contains_key("device.material_owner")).filter_map(|d| d.values.get_mut("device.material_owner")) {
            if let Some(to) = back.get(owner.as_str()) {
                *owner = to.clone();
            }
        }
        prj.sync_device_ids();
    }
    crate::macro_class::update_devices(prj, pi, &ids, at, &content, held);
    prj.drop_unused_tags(numbering);
    // An auxiliary function stays one beside the main function of its device outside the box.
    let mains: std::collections::BTreeSet<String> = if auxiliary.is_empty() {
        Default::default()
    } else {
        prj.pages.iter().flat_map(|p| &p.symbols).filter(|s| !ids.contains(&s.id) && !s.auxiliary && crate::placements::draws_main(prj, s)).map(|s| s.tag.clone()).collect()
    };
    let again: std::collections::BTreeSet<u64> = auxiliary.iter().filter_map(|id| new.get(id)).copied().collect();
    prj.pages[pi].symbols.iter_mut().filter(|s| again.contains(&s.id) && mains.contains(&s.tag)).for_each(|s| s.auxiliary = true);
    // Further placements of the replaced functions, in the box and elsewhere, stay theirs.
    crate::placements::renumbered(prj, &new);
    // So do the cores that carry their connections and the harness wires.
    for c in &mut prj.cables {
        c.remap_connections(|id| Some(new.get(&id).copied().unwrap_or(id)));
    }
    for h in &mut prj.harnesses {
        h.remap_wires(|id| Some(new.get(&id).copied().unwrap_or(id)));
    }
    let wires = if m.autoconnect { routing::apply_autoconnect_to(prj, pi, &ids, Some(&ids)) } else { Vec::new() };
    if let Some(x) = prj.pages[pi].macro_boxes.iter_mut().find(|x| x.id == b.id) {
        x.items = ids.into_iter().chain(wires).collect();
        x.source = source(m);
    }
    if m.is_class() {
        crate::macros::keep(prj, m);
    } else {
        prj.component_classes.retain(|k| k.name != m.name);
    }
    Ok(())
}

/// Saves the items of a box back into the library as the box's macro (its variant, for a macro
/// with parameters the one its values choose, or its further representation type, if it has one);
/// the other variants and types and the parameters stay. Placeholder values of the box are not
/// turned back into placeholders.
pub fn save_to_library(prj: &mut Project, page_i: usize, id: u64, lib: &mut MacroLibrary) -> Result<(), String> {
    let b = prj.pages[page_i].macro_boxes.iter().find(|b| b.id == id).cloned().ok_or_else(|| openecraft_i18n::tr("Unknown macro box").to_string())?;
    let items = live_items(&prj.pages[page_i], &b);
    if items.is_empty() {
        return Err(openecraft_i18n::tr("The macro box has no items left").into());
    }
    let mut m = crate::macros::from_selection(&prj.pages[page_i], &items, &b.name);
    crate::placements::detach_lone(&mut m.clip.symbols.iter_mut().collect::<Vec<_>>(), prj, crate::properties::row_texts);
    crate::line::give_shown(prj, &mut m.clip.wires);
    m.include_properties(prj);
    // The parameters of a macro this library does not have are those of the one the project keeps.
    if let Some(kept) = crate::macros::kept(prj, &b.name).filter(|_| lib.get(&b.name).is_none()) {
        lib.upsert(kept.clone());
    }
    // The box shows the macro's own items, not those of a further type.
    let own = lib.get(&b.name).is_none_or(|old| b.representation.is_empty() || b.representation == old.representation_key());
    m.representation = b.representation.clone();
    let mut variant = b.variant.clone();
    if let Some(old) = lib.get(&b.name) {
        if old.is_class() {
            // Its symbols with inputs and its devices are needed wherever it is inserted.
            m.clip.include_project_data(prj);
            if own {
                variant = old.with_variant(&b.variant).unwrap_or_else(|| old.clone()).placed(prj, &b.values)?.variant;
            }
        } else if variant.is_empty() {
            variant = old.main_variant().to_string();
        }
        m.description = old.drawn(&variant).map_or_else(|| old.description.clone(), |v| v.description);
        m.autoconnect = old.autoconnect;
    }
    if let Some(mut changed) = lib.get(&b.name).filter(|_| !own).cloned() {
        // Only the drawing of its type changes, not the macro's own.
        for d in m.properties {
            match changed.properties.iter_mut().find(|e| e.key == d.key) {
                Some(e) => *e = d,
                None => changed.properties.push(d),
            }
        }
        changed.set_representation(MacroRepresentation { kind: b.representation.clone(), clip: m.clip, ..Default::default() })?;
        lib.upsert(changed);
    } else if variant.is_empty() {
        lib.upsert(m);
    } else {
        lib.upsert_variant(m, &variant);
    }
    let saved = library_macro(prj, lib, &b);
    let source = saved.as_ref().map_or(0, source);
    if let Some(m) = saved {
        crate::macros::keep(prj, &m);
    }
    if let Some(x) = prj.pages[page_i].macro_boxes.iter_mut().find(|x| x.id == id) {
        x.source = source;
    }
    Ok(())
}

/// Removes a box; its items stay on the page.
pub fn remove(prj: &mut Project, page_i: usize, id: u64) -> bool {
    let before = prj.pages[page_i].macro_boxes.len();
    prj.pages[page_i].macro_boxes.retain(|b| b.id != id);
    prj.pages[page_i].macro_boxes.len() < before
}

/// Removes boxes whose items are all gone; returns how many.
pub fn remove_empty(prj: &mut Project) -> usize {
    let mut n = 0;
    for i in 0..prj.pages.len() {
        let pg = &prj.pages[i];
        let all: BTreeSet<u64> = if pg.macro_boxes.is_empty() { continue } else { ops::all_ids(pg).into_iter().collect() };
        let empty = pg.macro_boxes.iter().filter(|b| !b.items.iter().any(|i| all.contains(i))).count();
        if empty > 0 {
            prj.pages[i].macro_boxes.retain(|b| b.items.iter().any(|i| all.contains(i)));
            n += empty;
        }
    }
    n
}
