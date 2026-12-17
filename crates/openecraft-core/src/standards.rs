//! The standards of a project and the one resolver of the library kinds (roadmap 3.6,
//! `docs/architecture/standards.md`).
//!
//! A project lists its standards in order; a key (the number of a part, the name of a macro) is
//! looked up in the first standard, then the next, down to General, and the first that has it
//! wins. General is always the last fallback and is the project's own fields (`forms`,
//! `symbols`, `layout.macros`, …) and the built-in items, so that a project without a list
//! behaves as before. The items of every other standard live beside them in [`Standards`],
//! each as the JSON of its kind: they are the files `library/<standard>/<kind>/` of the project
//! folder (`storage::library`). A kind may have a list of its own.
//!
//! The resolver is the same for every kind of [`kinds`]; typed lookups ask it
//! ([`Standards::item`]) and fall back to General, which is their old path. The answer is kept
//! per key and dropped when the list or an item changes.
//!
//! shortcut: a pin ([`Standards::pin`]) is stored and honoured by [`Standards::resolve_for`], but
//! the drawing, the index and the netlist look symbols up by key, so a pinned symbol still takes
//! the key's winner; resolving placed symbols by object id is the rest of roadmap 3.6.
//! shortcut: only the [`ROUTED`] kinds are read by their lookups, the others keep reading General
//! (the check lists only routed kinds); route one by asking [`Standards::item`] in its lookup and adding it there.

use openecraft_i18n::{tr, tr_fmt};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::any::Any;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// The standard that holds what is the same everywhere: always the last of every list.
pub const GENERAL: &str = "general";

/// The kinds of library items every list resolves: those of `storage::library` (a test compares them).
pub const KINDS: [&str; 16] = [
    "part", "symbol", "title_block", "plot_frame", "macro", "report_scheme", "property_scheme", "function_definition", "property", "table", "rule_set", "page_template", "layer", "plot_style", "report_form", "dictionary_entry",
];

/// The kinds whose lookups ask the resolver; the others still read General only.
pub const ROUTED: [&str; 9] = ["symbol", "title_block", "plot_frame", "macro", "report_scheme", "property_scheme", "function_definition", "page_template", "report_form"];

/// The name of a routed kind as shown in messages.
pub fn kind_title(kind: &str) -> String {
    match kind {
        "symbol" => tr("Symbol"),
        "title_block" => tr("Title block"),
        "plot_frame" => tr("Plot frame"),
        "macro" => tr("Macro"),
        "report_scheme" => tr("Report scheme"),
        "property_scheme" => tr("Property arrangement"),
        "function_definition" => tr("Function definition"),
        "page_template" => tr("Page template"),
        "report_form" => tr("Report form"),
        other => return other.to_string(),
    }
    .to_string()
}

pub fn kinds() -> impl Iterator<Item = &'static str> {
    KINDS.into_iter()
}

/// The name of a standard as it is stored and as its folder is called: lower case letters, digits, `_` and `-`.
pub fn normalize(name: &str) -> Result<String, String> {
    let n = name.trim().to_lowercase();
    if n.is_empty() || n.len() > 40 || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Err(tr_fmt!("{} is not a name of a standard (letters, digits, _ and -, at most 40)", name.trim()));
    }
    Ok(n)
}

fn check_kind(kind: &str) -> Result<(), String> {
    if kinds().any(|k| k == kind) { Ok(()) } else { Err(tr_fmt!("Unknown kind of library item: {}", kind)) }
}

/// The JSON of an item and its decoded form, made once per item.
#[derive(Default)]
struct Decoded(OnceLock<Option<Box<dyn Any + Send + Sync>>>);

impl Clone for Decoded {
    fn clone(&self) -> Self {
        Decoded::default()
    }
}

impl std::fmt::Debug for Decoded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Decoded")
    }
}

/// One item of a standard other than General.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub standard: String,
    pub kind: String,
    pub key: String,
    pub item: Value,
    #[serde(skip)]
    decoded: Decoded,
}

impl PartialEq for Item {
    fn eq(&self, o: &Self) -> bool {
        (&self.standard, &self.kind, &self.key) == (&o.standard, &o.kind, &o.key) && same(&self.item, &o.item)
    }
}

/// Equal as JSON, a number written `1` the same as one written `1.0` (the files write floats without a point).
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) if x.is_f64() || y.is_f64() => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, x)| y.get(k).is_some_and(|y| same(x, y))),
        _ => a == b,
    }
}

impl Item {
    /// The item as the type of its kind; the same for every call, `None` when it is not one.
    pub fn get<T: DeserializeOwned + Any + Send + Sync>(&self) -> Option<&T> {
        self.decoded.0.get_or_init(|| serde_json::from_value::<T>(self.item.clone()).ok().map(|t| Box::new(t) as Box<dyn Any + Send + Sync>)).as_ref()?.downcast_ref::<T>()
    }
}

/// Which item wins for a key, by kind and key.
#[derive(Default)]
struct Cache(Mutex<HashMap<String, HashMap<String, Option<usize>>>>);

impl Clone for Cache {
    fn clone(&self) -> Self {
        Cache::default()
    }
}

impl std::fmt::Debug for Cache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Cache")
    }
}

static STAMPS: AtomicU64 = AtomicU64::new(1);

fn items_empty(items: &Arc<Vec<Item>>) -> bool {
    items.is_empty()
}

/// Sorted by standard, kind and key (the lookups search it), the last of a repeated key wins.
fn sorted_items<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Arc<Vec<Item>>, D::Error> {
    let mut v = Vec::<Item>::deserialize(d)?;
    v.reverse();
    v.sort_by(|a, b| (&a.standard, &a.kind, &a.key).cmp(&(&b.standard, &b.kind, &b.key)));
    v.dedup_by(|b, a| (&a.standard, &a.kind, &a.key) == (&b.standard, &b.kind, &b.key));
    Ok(Arc::new(v))
}

fn fresh_stamp() -> u64 {
    STAMPS.fetch_add(1, Ordering::Relaxed)
}

/// The list of standards of a project, its pins and the items of the standards beside General.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Standards {
    /// The standards before General; empty: no setting.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    order: Vec<String>,
    /// The lists of kinds that have one of their own.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    kinds: BTreeMap<String, Vec<String>>,
    /// Placed objects (by object id) that stay on one standard.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pins: BTreeMap<u64, String>,
    /// By standard, kind and key.
    #[serde(skip_serializing_if = "items_empty", deserialize_with = "sorted_items")]
    items: Arc<Vec<Item>>,
    /// Fresh for every value made by `Default` or read from JSON: tables made from the items compare it.
    #[serde(skip, default = "fresh_stamp")]
    stamp: u64,
    #[serde(skip)]
    cache: Cache,
}

impl PartialEq for Standards {
    fn eq(&self, o: &Self) -> bool {
        (&self.order, &self.kinds, &self.pins) == (&o.order, &o.kinds, &o.pins) && (Arc::ptr_eq(&self.items, &o.items) || self.items == o.items)
    }
}

/// An item taken from a standard further down the list than the first.
#[derive(Clone, Debug, PartialEq)]
pub struct Lower {
    pub kind: String,
    pub key: String,
    pub standard: String,
    /// The first standard of the list of the kind.
    pub first: String,
}

impl Standards {
    pub fn is_empty(&self) -> bool {
        self.order.is_empty() && self.kinds.is_empty() && self.pins.is_empty() && self.items.is_empty()
    }

    /// Changes whenever the list, a pin or an item changes: tables made from the items keep it.
    pub fn stamp(&self) -> u64 {
        self.stamp
    }

    fn changed(&mut self) {
        self.cache = Cache::default();
        self.stamp = fresh_stamp();
    }

    /// The standards of the project before General, in order.
    pub fn order(&self) -> &[String] {
        &self.order
    }

    /// Sets the list of the project: names are normalized, a repeated name keeps its first place and General is left out (it is last).
    pub fn set_order(&mut self, standards: &[String]) -> Result<(), String> {
        self.order = Self::clean(standards)?;
        self.changed();
        Ok(())
    }

    fn clean(standards: &[String]) -> Result<Vec<String>, String> {
        let mut out: Vec<String> = Vec::new();
        for s in standards {
            let n = normalize(s)?;
            if n != GENERAL && !out.contains(&n) {
                out.push(n);
            }
        }
        Ok(out)
    }

    /// The list a kind has of its own.
    pub fn kind_order(&self, kind: &str) -> Option<&[String]> {
        self.kinds.get(kind).map(Vec::as_slice)
    }

    /// Gives a kind a list of its own, `None` takes it back to the list of the project.
    pub fn set_kind_order(&mut self, kind: &str, standards: Option<&[String]>) -> Result<(), String> {
        check_kind(kind)?;
        match standards {
            Some(list) => self.kinds.insert(kind.into(), Self::clean(list)?),
            None => self.kinds.remove(kind),
        };
        self.changed();
        Ok(())
    }

    /// The standards a kind is looked up in, General last.
    pub fn list(&self, kind: &str) -> Vec<&str> {
        let own = self.kinds.get(kind).unwrap_or(&self.order);
        own.iter().map(String::as_str).chain([GENERAL]).collect()
    }

    pub fn pin(&mut self, object: u64, standard: &str) -> Result<(), String> {
        self.pins.insert(object, normalize(standard)?);
        self.changed();
        Ok(())
    }

    /// Whether the object was pinned.
    pub fn unpin(&mut self, object: u64) -> bool {
        let was = self.pins.remove(&object).is_some();
        if was {
            self.changed();
        }
        was
    }

    pub fn pinned(&self, object: u64) -> Option<&str> {
        self.pins.get(&object).map(String::as_str)
    }

    pub fn pins(&self) -> &BTreeMap<u64, String> {
        &self.pins
    }

    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Puts an item into a standard other than General (General is the project's own fields), replacing the one of its key.
    pub fn add_item(&mut self, standard: &str, kind: &str, key: &str, item: Value) -> Result<(), String> {
        let standard = normalize(standard)?;
        if standard == GENERAL {
            return Err(tr("The items of General are the project's own").to_string());
        }
        check_kind(kind)?;
        if key.is_empty() {
            return Err(tr("A library item needs a key").to_string());
        }
        let new = Item { standard, kind: kind.into(), key: key.into(), item, decoded: Decoded::default() };
        let at = |i: &Item| (i.standard.as_str(), i.kind.as_str(), i.key.as_str()).cmp(&(new.standard.as_str(), new.kind.as_str(), new.key.as_str()));
        let items = Arc::make_mut(&mut self.items);
        match items.binary_search_by(at) {
            Ok(i) => items[i] = new,
            Err(i) => items.insert(i, new),
        }
        self.changed();
        Ok(())
    }

    pub fn remove_item(&mut self, standard: &str, kind: &str, key: &str) -> bool {
        let Some(at) = self.position(standard, kind, key) else { return false };
        Arc::make_mut(&mut self.items).remove(at);
        self.changed();
        true
    }

    /// The item of this standard, wherever it ranks.
    pub fn item_of(&self, standard: &str, kind: &str, key: &str) -> Option<&Item> {
        self.position(standard, kind, key).map(|i| &self.items[i])
    }

    /// The items are sorted by standard, kind and key.
    fn position(&self, standard: &str, kind: &str, key: &str) -> Option<usize> {
        self.items.binary_search_by(|i| (i.standard.as_str(), i.kind.as_str(), i.key.as_str()).cmp(&(standard, kind, key))).ok()
    }

    fn winner_in(&self, list: &[&str], kind: &str, key: &str) -> Option<usize> {
        list.iter().filter(|s| **s != GENERAL).find_map(|s| self.position(s, kind, key))
    }

    /// The item that wins for a key: the first standard of the list that has it. `None`: General does (the project's own fields and the built-in items).
    pub fn resolve(&self, kind: &str, key: &str) -> Option<&Item> {
        if self.items.is_empty() {
            return None;
        }
        let mut cache = self.cache.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(found) = cache.get(kind).and_then(|k| k.get(key)) {
            return found.map(|i| &self.items[i]);
        }
        let found = self.winner_in(&self.list(kind), kind, key);
        cache.entry(kind.into()).or_default().insert(key.into(), found);
        found.map(|i| &self.items[i])
    }

    /// [`Standards::resolve`] for a placed object: a pinned object takes its standard first (General: the project's own item), and goes down the list from there only when that standard lacks the key.
    pub fn resolve_for(&self, kind: &str, key: &str, object: Option<u64>) -> Option<&Item> {
        match object.and_then(|o| self.pinned(o)) {
            Some(GENERAL) => None,
            Some(s) => self.item_of(s, kind, key).or_else(|| self.resolve(kind, key)),
            None => self.resolve(kind, key),
        }
    }

    /// The winner of a key as the type of its kind; `None`: General has it (or the item is no such type).
    pub fn item<T: DeserializeOwned + Any + Send + Sync>(&self, kind: &str, key: &str) -> Option<&T> {
        self.resolve(kind, key)?.get::<T>()
    }

    /// Every key of a kind that a standard beside General wins, with that item.
    pub fn winners<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a Item> {
        self.items.iter().filter(move |i| i.kind == kind && self.resolve(kind, &i.key).is_some_and(|w| std::ptr::eq(w, *i)))
    }

    /// The items of a routed kind that come from a standard further down the list than the first, General aside.
    pub fn lower(&self) -> Vec<Lower> {
        let mut out: Vec<Lower> = Vec::new();
        for i in self.items.iter().filter(|i| ROUTED.contains(&i.kind.as_str())) {
            let list = self.list(&i.kind);
            let first = list[0];
            if first != i.standard && self.resolve(&i.kind, &i.key).is_some_and(|w| std::ptr::eq(w, i)) {
                out.push(Lower { kind: i.kind.clone(), key: i.key.clone(), standard: i.standard.clone(), first: first.into() });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
