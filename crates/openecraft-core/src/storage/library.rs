//! Library items as files of the project folder: `library/<standard>/<kind>/<stem>.json`,
//! one item (a part, a symbol, a macro, a title block, a plot frame, a report scheme, a function definition, a property, a table, a rule set, a page template, a
//! property arrangement) in a
//! minimal envelope (format version, ID, kind, standard, key, name, the item). The
//! file is pretty JSON, one value per line with a fixed order of the keys, so that
//! it is the same bytes under every save and merges as text. The order of the items
//! of a kind is `library/<standard>/<kind>.order.json`.
//!
//! The project keeps its items in the same fields as before: [`extract`] takes them
//! out of the files of the split format (`storage::split`) and [`restore`] puts them
//! back, so that `Project` and its callers do not change. An item has the stem of its
//! record file in `data/`, so a folder written before has the same items under
//! `data/`: both are read (the library file wins) and the next save moves them.
//! Parts are the exception: they are written to `data/parts/` (`storage::parts`) in the same file.
//! The standard is `general` until the standards of a project are used (3.4).
//! The hidden ID is a UUIDv7 that the file keeps ([`keep_ids`]: the ID of the file on disk for the same key). shortcut: a renamed key is a new file with a new ID, the content hashes and revisions of 3.13 follow renames

/// Version of the folder format that holds every library kind and the items of the standards beside General
/// (`library/<standard>/`, 3.6; `store::layout`): older builds refuse it.
pub const FOLDER_LAYOUT: u32 = 5;

use crate::storage::canonical::{file as line, plain};
use crate::storage::{self, file_stem as stem_of, record_path, Files};
use openecraft_i18n::tr_fmt;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub mod revisions;

/// The folder of the library files in a project folder.
pub const DIR: &str = "library";
/// The standard folder of all items.
pub const STANDARD: &str = crate::standards::GENERAL;
/// Version of the envelope.
pub const VERSION: u32 = 1;

/// Where the project keeps the items of a kind.
enum Source {
    /// A list stored as one record file per item (`data/<folder>/`), named by this field.
    List { folder: &'static str, key: &'static str },
    /// A list field of a whole-file record (`data/forms.json`, `data/layout.json`, or the index with `at` naming the objects down to it), keyed by this field of the item.
    Whole { file: &'static str, at: &'static [&'static str], field: &'static str, key: &'static str },
    /// A map field of a whole-file record, one item per entry, keyed by the map key.
    Map { file: &'static str, field: &'static str },
    /// A whole-file record that is the list itself (`data/page_templates.json`), keyed by `name`.
    Array { file: &'static str },
}

struct Kind {
    name: &'static str,
    source: Source,
}

impl Kind {
    /// The whole-file record the items of the kind are taken out of.
    fn record(&self) -> Option<&'static str> {
        match self.source {
            Source::Whole { file, .. } | Source::Map { file, .. } | Source::Array { file } => Some(file),
            Source::List { .. } => None,
        }
    }
}

/// Parts are no library items of the folder any more: they are files of `data/parts/` ([`part_file`]); the
/// library files of folders written before are still read ([`restore`]) and removed by the first commit.
const PART: &str = "part";
const FORMS: &str = "data/forms.json";

const PROPERTIES: &str = "data/property_db.json";

const KINDS: [Kind; 16] = [
    Kind { name: "part", source: Source::List { folder: "parts", key: "number" } },
    Kind { name: "symbol", source: Source::List { folder: "symbols", key: "key" } },
    Kind { name: "title_block", source: Source::Whole { file: FORMS, at: &[], field: "title_blocks", key: "name" } },
    Kind { name: "plot_frame", source: Source::Whole { file: FORMS, at: &[], field: "frames", key: "name" } },
    Kind { name: "macro", source: Source::Whole { file: "data/layout.json", at: &[], field: "macros", key: "name" } },
    Kind { name: "report_scheme", source: Source::Whole { file: FORMS, at: &[], field: "schemes", key: "name" } },
    Kind { name: "property_scheme", source: Source::Whole { file: PROPERTIES, at: &[], field: "schemes", key: "name" } },
    Kind { name: "function_definition", source: Source::Whole { file: PROPERTIES, at: &[], field: "functions", key: "key" } },
    Kind { name: "property", source: Source::Whole { file: PROPERTIES, at: &[], field: "properties", key: "key" } },
    Kind { name: "table", source: Source::Whole { file: PROPERTIES, at: &[], field: "replacements", key: "name" } },
    Kind { name: "rule_set", source: Source::Whole { file: "data/electrical.json", at: &[], field: "rule_sets", key: "id" } },
    Kind { name: "page_template", source: Source::Array { file: "data/page_templates.json" } },
    Kind { name: "layer", source: Source::Whole { file: storage::INDEX, at: &["project"], field: "layers", key: "name" } },
    Kind { name: "plot_style", source: Source::Whole { file: storage::INDEX, at: &["project", "plot_table"], field: "styles", key: "name" } },
    Kind { name: "report_form", source: Source::Map { file: FORMS, field: "reports" } },
    Kind { name: "dictionary_entry", source: Source::Map { file: "data/languages.json", field: "dictionary" } },
];

/// The kinds that folder layout 4 added: a build of layout 3 ignores their files.
const SINCE_LAYOUT_4: [&str; 4] = ["layer", "plot_style", "report_form", "dictionary_entry"];

type Fields = BTreeMap<String, Box<RawValue>>;

#[derive(Serialize, Deserialize)]
struct Envelope {
    format: u32,
    id: String,
    kind: String,
    standard: String,
    key: String,
    name: String,
    item: Value,
}

fn item_dir(kind: &Kind) -> String {
    format!("{DIR}/{STANDARD}/{}/", kind.name)
}

fn order_path(kind: &Kind) -> String {
    format!("{DIR}/{STANDARD}/{}.order.json", kind.name)
}

/// The standard, kind and file of a path of a library file: `library/<standard>/<kind>/<file>.json`
/// (the order of a kind: `library/<standard>/<kind>.order.json`, kind and no file).
fn parts(rel: &str) -> Option<(&str, &str, Option<&str>)> {
    let rest = rel.strip_prefix(DIR)?.strip_prefix('/')?;
    let (standard, rest) = rest.split_once('/')?;
    if standard.is_empty() || !standard.chars().all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '-')) {
        return None;
    }
    match rest.split('/').collect::<Vec<_>>()[..] {
        [kind, file] if KINDS.iter().any(|k| k.name == kind) && file.ends_with(".json") && file != ".json" => Some((standard, kind, Some(file))),
        [file] => file.strip_suffix(".order.json").filter(|kind| KINDS.iter().any(|k| k.name == *kind)).map(|kind| (standard, kind, None)),
        _ => None,
    }
}

/// The names of the kinds of library items.
pub fn kind_names() -> impl Iterator<Item = &'static str> {
    KINDS.iter().map(|k| k.name)
}

/// The path is a library file this version reads and writes: of General, or of another standard
/// (their items are [`crate::standards::Item`]s of the index).
pub fn is_file(rel: &str) -> bool {
    parts(rel).is_some()
}

/// The path is a file of a standard beside General (a build of layout 4 ignores it).
pub fn is_standard_file(rel: &str) -> bool {
    parts(rel).is_some_and(|(standard, ..)| standard != STANDARD)
}

/// The path is a library file of a kind that folder layout 4 added (the layout 3 build ignores it).
pub fn is_newer_file(rel: &str) -> bool {
    parts(rel).is_some_and(|(standard, kind, _)| standard == STANDARD && SINCE_LAYOUT_4.contains(&kind))
}

/// The file of an item.
fn envelope(kind: &Kind, key: &str, item: Value) -> Envelope {
    envelope_in(STANDARD, kind.name, key, item)
}

fn envelope_in(standard: &str, kind: &str, key: &str, item: Value) -> Envelope {
    let name = item.get("name").and_then(Value::as_str).unwrap_or(key).to_string();
    let id = crate::storage::sha256(format!("{standard}/{kind}/{key}").as_bytes())[..32].to_string();
    Envelope { format: VERSION, id, kind: kind.into(), standard: standard.into(), key: key.into(), name, item }
}

fn wrap(kind: &Kind, key: &str, item: Value) -> Result<Vec<u8>, String> {
    line(&envelope(kind, key, item))
}

/// The file of a part, as the project writes it into `data/parts/` (`storage::parts`): the envelope of the
/// library in the canonical form, so that a merge of the file leaves it as it is.
pub(crate) fn part_file(number: &str, item: Value) -> Result<Vec<u8>, String> {
    line(&envelope(&KINDS[0], number, item))
}

/// The library file of the part with this stem (`storage::file_stem`) and the order of the parts there, as
/// folders written before have them.
pub(crate) fn part_library_path(stem: &str) -> String {
    format!("{}{stem}.json", item_dir(&KINDS[0]))
}

pub(crate) fn part_library_order() -> String {
    order_path(&KINDS[0])
}

fn order_file(stems:&[String]) -> Result<Vec<u8>, String> {
    serde_json::to_string_pretty(stems).map(|text| (text + "\n").into_bytes()).map_err(|e| e.to_string())
}

fn stem_of_path(path: &str) -> &str {
    path.rsplit('/').next().and_then(|f| f.strip_suffix(".json")).unwrap_or_default()
}

/// Writes items (key, item) as library files of the kind and their order. Not done (false) when an item has no
/// usable key or two have the same file: they stay in the record.
fn put_entries(files: &mut Files, kind: &Kind, entries: Vec<(Option<String>, Value)>) -> Result<bool, String> {
    let stems: Vec<String> = entries.iter().filter_map(|(key, _)| key.as_deref().map(stem_of)).collect();
    if entries.is_empty() || stems.len() != entries.len() || stems.iter().collect::<BTreeSet<_>>().len() != entries.len() {
        return Ok(false);
    }
    for ((key, item), stem) in entries.into_iter().zip(&stems) {
        files.insert(format!("{}{stem}.json", item_dir(kind)), wrap(kind, key.as_deref().unwrap_or_default(), item)?);
    }
    files.insert(order_path(kind), order_file(&stems)?);
    Ok(true)
}

/// The items of a list, keyed by this field of each.
fn put_items(files: &mut Files, kind: &Kind, key: &str, list: Vec<Value>) -> Result<bool, String> {
    let entries = list.into_iter().map(|item| (item.get(key).and_then(Value::as_str).filter(|n| !n.is_empty()).map(String::from), item)).collect();
    put_entries(files, kind, entries)
}

/// Calls `f` with the object `at` names inside `fields` (no step: `fields` itself); when `f` says it changed
/// the object (true), the object is put back.
fn descend(fields: &mut Fields, at: &[&str], f: &mut dyn FnMut(&mut Fields) -> Result<bool, String>) -> Result<bool, String> {
    let Some((first, rest)) = at.split_first() else { return f(fields) };
    let Some(mut inner) = fields.get(*first).and_then(|raw| serde_json::from_str::<Fields>(raw.get()).ok()) else { return Ok(false) };
    if !descend(&mut inner, rest, f)? {
        return Ok(false);
    }
    fields.insert((*first).into(), serde_json::value::to_raw_value(&inner).map_err(|e| e.to_string())?);
    Ok(true)
}

/// The fields of a whole-file record.
fn read_fields(files: &Files, file: &str) -> Result<Option<Fields>, String> {
    files.get(file).map(|content| serde_json::from_slice(&plain(content)).map_err(|e| e.to_string())).transpose()
}

/// Takes the items out of the files of the split format and puts them into library
/// files (in place, the content of every file as the project writes it). Returns the
/// paths in `data/` the items came from. An item without a usable key stays where it
/// was.
pub fn extract(files: &mut Files) -> Result<Vec<String>, String> {
    let mut moved = Vec::new();
    for kind in KINDS.iter().filter(|k| k.name != PART) {
        match kind.source {
            Source::List { folder, key } => {
                let prefix = format!("data/{folder}/");
                let paths: Vec<String> = files.keys().filter(|p| p.starts_with(&prefix) && p.ends_with(".json")).cloned().collect();
                for path in paths {
                    if path == format!("{prefix}order.json") {
                        let stems: Vec<String> = serde_json::from_slice(&plain(&files[&path])).map_err(|e| e.to_string())?;
                        files.remove(&path);
                        files.insert(order_path(kind), order_file(&stems)?);
                        moved.push(path);
                        continue;
                    }
                    let item: Value = serde_json::from_slice(&plain(&files[&path])).map_err(|e| e.to_string())?;
                    let Some(text) = item.get(key).and_then(Value::as_str) else { continue };
                    let file = format!("{}{}.json", item_dir(kind), stem_of_path(&path));
                    let content = wrap(kind, text, item.clone())?;
                    files.remove(&path);
                    files.insert(file, content);
                    moved.push(path);
                }
            }
            Source::Whole { file, at, field, key } => {
                let Some(mut fields) = read_fields(files, file)? else { continue };
                let mut found = None;
                descend(&mut fields, at, &mut |inner| {
                    found = inner.get(field).and_then(|raw| serde_json::from_str::<Vec<Value>>(raw.get()).ok());
                    Ok(false)
                })?;
                let Some(list) = found else { continue };
                if !put_items(files, kind, key, list)? {
                    continue;
                }
                descend(&mut fields, at, &mut |inner| Ok(inner.remove(field).is_some()))?;
                files.insert(file.into(), line(&fields)?);
            }
            Source::Map { file, field } => {
                let Some(mut fields) = read_fields(files, file)? else { continue };
                let Some(map) = fields.get(field).and_then(|raw| serde_json::from_str::<BTreeMap<String, Value>>(raw.get()).ok()) else { continue };
                let entries = map.into_iter().map(|(key, item)| (Some(key).filter(|k| !k.is_empty()), item)).collect();
                if !put_entries(files, kind, entries)? {
                    continue;
                }
                fields.remove(field);
                files.insert(file.into(), line(&fields)?);
            }
            Source::Array { file } => {
                let Some(list) = files.get(file).and_then(|content| serde_json::from_slice::<Vec<Value>>(&plain(content)).ok()) else { continue };
                if put_items(files, kind, "name", list)? {
                    files.insert(file.into(), line(&Vec::<Value>::new())?);
                }
            }
        }
    }
    extract_standards(files)?;
    Ok(moved)
}

/// The items of the standards beside General, which the index holds as `project.standards.items`
/// ([`crate::standards`]), as files `library/<standard>/<kind>/<stem>.json`. A group of a standard and kind
/// whose keys give no usable and different file names stays in the index.
fn extract_standards(files: &mut Files) -> Result<(), String> {
    let Some(mut fields) = read_fields(files, storage::INDEX)? else { return Ok(()) };
    let Some(mut project) = fields.get("project").and_then(|raw| serde_json::from_str::<Fields>(raw.get()).ok()) else { return Ok(()) };
    let Some(mut standards) = project.get("standards").and_then(|raw| serde_json::from_str::<serde_json::Map<String, Value>>(raw.get()).ok()) else { return Ok(()) };
    let Some(Value::Array(list)) = standards.remove("items") else { return Ok(()) };
    let mut groups: BTreeMap<(String, String), Vec<(String, Value)>> = BTreeMap::new();
    let mut kept = Vec::new();
    for entry in list {
        let text = |name: &str| entry.get(name).and_then(Value::as_str).map(String::from);
        match (text("standard"), text("kind"), text("key"), entry.get("item")) {
            (Some(standard), Some(kind), Some(key), Some(item)) if standard != STANDARD && !key.is_empty() && KINDS.iter().any(|k| k.name == kind) => {
                groups.entry((standard, kind)).or_default().push((key, item.clone()));
            }
            _ => kept.push(entry),
        }
    }
    for ((standard, kind), entries) in groups {
        let stems: BTreeSet<String> = entries.iter().map(|(key, _)| stem_of(key)).collect();
        if stems.len() != entries.len() || !is_file(&format!("{DIR}/{standard}/{kind}/{}.json", stem_of(&entries[0].0))) {
            kept.extend(entries.into_iter().map(|(key, item)| json_item(&standard, &kind, &key, item)));
            continue;
        }
        for (key, item) in entries {
            files.insert(format!("{DIR}/{standard}/{kind}/{}.json", stem_of(&key)), line(&envelope_in(&standard, &kind, &key, item))?);
        }
    }
    if !kept.is_empty() {
        standards.insert("items".into(), Value::Array(kept));
    }
    let raw = (!standards.is_empty()).then(|| serde_json::value::to_raw_value(&standards)).transpose().map_err(|e| e.to_string())?;
    match raw {
        Some(raw) => project.insert("standards".into(), raw),
        None => project.remove("standards"),
    };
    fields.insert("project".into(), serde_json::value::to_raw_value(&project).map_err(|e| e.to_string())?);
    files.insert(storage::INDEX.into(), line(&fields)?);
    Ok(())
}

fn json_item(standard: &str, kind: &str, key: &str, item: Value) -> Value {
    serde_json::json!({ "standard": standard, "kind": kind, "key": key, "item": item })
}

/// Puts the items of the standards beside General into `standards.items` of the index, after those it
/// holds, in the order of standard, kind and key.
fn restore_standards(files: &mut Files, library: &Files) -> Result<(), String> {
    let mut found: Vec<Value> = Vec::new();
    for (path, content) in library.range(format!("{DIR}/")..).take_while(|(p, _)| p.starts_with(&format!("{DIR}/"))) {
        let Some((standard, kind, Some(_))) = parts(path).filter(|(standard, ..)| *standard != STANDARD) else { continue };
        let invalid = |why: String| tr_fmt!("Not a valid project file: {}", format!("{path}: {why}"));
        // A file that is no envelope is not ours: it stays where it is, as before standards had folders.
        let Ok(envelope) = serde_json::from_slice::<Envelope>(&plain(content)) else { continue };
        if envelope.format > VERSION {
            return Err(invalid(format!("format {}", envelope.format)));
        }
        found.push(json_item(standard, kind, &envelope.key, envelope.item));
    }
    if found.is_empty() {
        return Ok(());
    }
    let mut fields = read_fields(files, storage::INDEX)?.unwrap_or_default();
    let mut project = fields.get("project").and_then(|raw| serde_json::from_str::<Fields>(raw.get()).ok()).unwrap_or_default();
    let mut standards = project.get("standards").and_then(|raw| serde_json::from_str::<serde_json::Map<String, Value>>(raw.get()).ok()).unwrap_or_default();
    if let Some(Value::Array(list)) = standards.remove("items") {
        found.extend(list);
    }
    let at = |v: &Value| ["standard", "kind", "key"].map(|n| v.get(n).and_then(Value::as_str).unwrap_or_default().to_string());
    found.sort_by_key(at);
    standards.insert("items".into(), Value::Array(found));
    project.insert("standards".into(), serde_json::value::to_raw_value(&standards).map_err(|e| e.to_string())?);
    fields.insert("project".into(), serde_json::value::to_raw_value(&project).map_err(|e| e.to_string())?);
    files.insert(storage::INDEX.into(), line(&fields)?);
    Ok(())
}

/// A UUIDv7 text: 48 bits of Unix milliseconds `ms`, then the random bits `a` and `b`.
pub fn uuid7(ms: u64, a: u64, b: u64) -> String {
    format!("{:08x}-{:04x}-7{:03x}-{:04x}-{:012x}", ms >> 16, ms & 0xffff, a & 0xfff, 0x8000 | ((a >> 12) & 0x3fff), b & 0xffff_ffff_ffff)
}

fn is_uuid7(id: &str) -> bool {
    let b = id.as_bytes();
    b.len() == 36
        && b.iter().enumerate().all(|(i, c)| if matches!(i, 8 | 13 | 18 | 23) { *c == b'-' } else { c.is_ascii_hexdigit() })
        && b[14] == b'7'
        && matches!(b[19], b'8' | b'9' | b'a' | b'b' | b'A' | b'B')
}

/// Gives the item files (library and parts) their hidden ID: the one of the file `old` returns for the same path
/// and key, otherwise a new one from `mint`. `extract` and `part_file` write a placeholder derived from the key, which
/// an ID of a folder written before also is: it is replaced once. A repeated save keeps every ID.
pub fn keep_ids(files: &mut Files, old: &dyn Fn(&str) -> Option<Vec<u8>>, mint: &mut dyn FnMut() -> String) -> Result<(), String> {
    for (path, content) in files.iter_mut().filter(|(p, _)| is_file(p) || p.starts_with("data/parts/")) {
        let Ok(mut envelope) = serde_json::from_slice::<Envelope>(&plain(content)) else { continue };
        let kept = old(path).and_then(|bytes| serde_json::from_slice::<Envelope>(&plain(&bytes)).ok()).filter(|was| was.key == envelope.key && is_uuid7(&was.id));
        let id = match kept {
            Some(was) => was.id,
            None if is_uuid7(&envelope.id) => continue,
            None => mint(),
        };
        if id != envelope.id {
            envelope.id = id;
            *content = line(&envelope)?;
        }
    }
    Ok(())
}

/// The library files that replace removed record files of `data/`.
pub fn removals(removed: &BTreeSet<String>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for kind in KINDS.iter().filter(|k| k.name != PART) {
        if let Source::List { folder, .. } = kind.source {
            let prefix = format!("data/{folder}/");
            for path in removed.iter().filter(|p| p.starts_with(&prefix) && p.ends_with(".json")) {
                out.insert(if *path == format!("{prefix}order.json") { order_path(kind) } else { format!("{}{}.json", item_dir(kind), stem_of_path(path)) });
            }
        }
    }
    out
}

/// Of the library files that the folder knows, those of items of a whole-file record
/// that `changed` holds (before [`extract`]) or `removed` names (a record without items
/// is not written at all) which the new `files` (after it) no
/// longer hold.
pub fn stale<'a>(files: &Files, changed: &Files, removed: &BTreeSet<String>, known: impl Iterator<Item = &'a String>) -> BTreeSet<String> {
    let forms: Vec<&Kind> = KINDS.iter().filter(|k| k.record().is_some_and(|file| changed.contains_key(file) || removed.contains(file))).collect();
    // The items of the other standards are in the index: when it changed, the files it no longer yields are stale.
    let standards = changed.contains_key(storage::INDEX) || removed.contains(storage::INDEX);
    known.filter(|rel| !files.contains_key(*rel) && (forms.iter().any(|k| rel.starts_with(&item_dir(k)) || **rel == order_path(k)) || (standards && is_standard_file(rel)))).cloned().collect()
}

/// Sets `field` of the object `at` names in the whole-file record `file` (a new record when there is none).
fn put_field(files: &mut Files, file: &str, at: &[&str], field: &str, value: Box<RawValue>) -> Result<(), String> {
    let mut fields = read_fields(files, file)?.unwrap_or_default();
    let done = descend(&mut fields, at, &mut |inner| {
        inner.insert(field.into(), value.clone());
        Ok(true)
    })?;
    if done {
        files.insert(file.into(), line(&fields)?);
    }
    Ok(())
}

/// Puts the items of library files (by their path in the folder) into the files of
/// the split format, which `storage::join` reads. Items of the same stem replace
/// those of `data/`; the order of a kind replaces its order.
pub fn restore(files: &mut Files, library: &Files) -> Result<(), String> {
    restore_standards(files, library)?;
    for kind in &KINDS {
        let dir = item_dir(kind);
        let mut items: Vec<(String, Envelope)> = Vec::new();
        for (path, content) in library.range(dir.clone()..).take_while(|(p, _)| p.starts_with(&dir)) {
            let invalid = |why: String| tr_fmt!("Not a valid project file: {}", format!("{path}: {why}"));
            let envelope: Envelope = serde_json::from_slice(&plain(content)).map_err(|e| invalid(e.to_string()))?;
            if envelope.format > VERSION {
                return Err(invalid(format!("format {}", envelope.format)));
            }
            items.push((stem_of_path(path).to_string(), envelope));
        }
        let order: Option<Vec<String>> = match library.get(&order_path(kind)) {
            Some(content) => Some(serde_json::from_slice(&plain(content)).map_err(|e| tr_fmt!("Not a valid project file: {}", format!("{}: {e}", order_path(kind))))?),
            None => None,
        };
        match kind.source {
            Source::List { folder, .. } => {
                let folder = format!("data/{folder}");
                for (stem, envelope) in items {
                    files.insert(record_path(&folder, &stem, true), line(&envelope.item)?);
                }
                if let Some(mut stems) = order {
                    stems.retain(|stem| files.contains_key(&record_path(&folder, stem, true)));
                    files.insert(format!("{folder}/order.json"), line(&stems)?);
                }
            }
            Source::Whole { .. } | Source::Map { .. } | Source::Array { .. } => {
                if items.is_empty() {
                    continue;
                }
                let order = order.unwrap_or_default();
                let rank = |stem: &str| order.iter().position(|s| s == stem).unwrap_or(usize::MAX);
                items.sort_by_key(|(stem, _)| rank(stem));
                let list: Vec<&Value> = items.iter().map(|(_, envelope)| &envelope.item).collect();
                match kind.source {
                    Source::Whole { file, at, field, .. } => {
                        let value = serde_json::value::to_raw_value(&list).map_err(|e| e.to_string())?;
                        put_field(files, file, at, field, value)?;
                    }
                    Source::Map { file, field } => {
                        let map: BTreeMap<&str, &Value> = items.iter().map(|(_, envelope)| (envelope.key.as_str(), &envelope.item)).collect();
                        let value = serde_json::value::to_raw_value(&map).map_err(|e| e.to_string())?;
                        put_field(files, file, &[], field, value)?;
                    }
                    Source::Array { file } => {
                        files.insert(file.into(), line(&list)?);
                    }
                    Source::List { .. } => {}
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
