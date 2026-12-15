//! The file tools of a split project (plan 3.25a, PR 7): what `fmt`, `check_files`, `show_file` and
//! `find_device` of the command line and the MCP server run. They work on the text of the files
//! ([`Files`], read through [`fs`]), so they also name a file and a line for a file that does not
//! parse and never need the project in memory.
//!
//! - [`format`] is the canonical text of a file ([`canonical::text`]): key order, one property per
//!   line, ids as `"client.counter"`, whole numbers without `.0`. A file of a known record type (cables,
//!   harnesses, devices, strips, plugs, PLC cards) is also read and written through its type, so
//!   that fields that hold their default are left out; the other files keep them.
//! - [`check`] finds the files that do not parse or do not match their types, ids that are malformed
//!   or defined twice, references to objects that do not exist, client numbers without a client file
//!   and records in the wrong file.
//! - [`show`] and [`find_device`] print records with every id followed by the name it refers to.

use super::{canonical, group, parts, Files, Index, INDEX};
use crate::model::harness::Harness;
use crate::model::plugs::PlugData;
use crate::model::{Cable, DeviceData, Page, Part, PlcCard, Project, StripData};
use crate::objectid::client_of;
use crate::storage::fs;
use openecraft_i18n::{tr, tr_fmt};
use serde::de::{DeserializeOwned, MapAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The index of a project folder.
pub const INDEX_FILE: &str = "project.json";

/// A problem of a file; `line` is 1-based, 0 for the whole file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub message: String,
}

impl Finding {
    /// `file:line: message`.
    pub fn text(&self) -> String {
        if self.line == 0 {
            format!("{}: {}", self.file, self.message)
        } else {
            format!("{}:{}: {}", self.file, self.line, self.message)
        }
    }
}

/// The folder of a project: `path` (a folder, or a file of the project) or the nearest folder above
/// it that holds `project.json`.
pub fn project_dir(path: &Path) -> Result<PathBuf, String> {
    let start = fs::canonicalize(path).map_err(|e| tr_fmt!("Cannot read {}: {}", path.display(), openecraft_i18n::io_error(&e)))?;
    let mut dir = if fs::is_dir(&start) { Some(start.as_path()) } else { start.parent() };
    while let Some(d) = dir {
        if fs::is_file(d.join(INDEX_FILE)) {
            return Ok(d.to_path_buf());
        }
        dir = d.parent();
    }
    Err(tr_fmt!("{} is not in a project folder (no {} found)", path.display(), INDEX_FILE))
}

/// A file the split format writes: the index, the pages and the data.
pub fn is_project_file(path: &str) -> bool {
    path.ends_with(".json") && (path == INDEX_FILE || path.starts_with("pages/") || path.starts_with("data/"))
}

/// The JSON files of the project folder `dir` by their path in it.
pub fn read_folder(dir: &Path) -> Result<Files, String> {
    let mut files = Files::new();
    let mut todo = vec![(String::new(), dir.to_path_buf())];
    while let Some((rel, path)) = todo.pop() {
        for entry in fs::list(&path).map_err(|e| tr_fmt!("Cannot read {}: {}", path.display(), openecraft_i18n::io_error(&e)))? {
            let Some(name) = entry.path.file_name().and_then(|n| n.to_str()) else { continue };
            let name = if rel.is_empty() { name.to_string() } else { format!("{rel}/{name}") };
            if entry.stat.is_dir {
                if rel.is_empty() && (name == "pages" || name == "data") || !rel.is_empty() {
                    todo.push((name, entry.path));
                }
            } else if is_project_file(&name) {
                files.insert(name, fs::read(&entry.path).map_err(|e| tr_fmt!("Cannot read {}: {}", entry.path.display(), openecraft_i18n::io_error(&e)))?);
            }
        }
    }
    Ok(files)
}

/// The file through its type: defaults left out. Pages are not here: their references to the structure
/// are written by the project, not by the page alone., the text of the file as `canonical::file` writes it.
/// `None` if the file has no type or does not match it, or the result would not be stable.
fn through_type(path: &str, bytes: &[u8]) -> Option<Vec<u8>> {
    fn round<T: Serialize + DeserializeOwned>(bytes: &[u8]) -> Option<Vec<u8>> {
        let write = |bytes: &[u8]| canonical::file(&serde_json::from_slice::<T>(&canonical::plain(bytes)).ok()?).ok();
        let once = write(bytes)?;
        (write(&once)? == once).then_some(once)
    }
    let parts: Vec<&str> = path.split('/').collect();
    match (parts[0], parts.get(1).copied(), parts.len()) {
        ("data", Some("cables"), 3) if parts[2] != "order.json" => round::<BTreeMap<String, Cable>>(bytes),
        ("data", Some("cables"), 4) => round::<Cable>(bytes),
        ("data", Some("harnesses"), 3) if parts[2] != "order.json" => round::<BTreeMap<String, Harness>>(bytes),
        ("data", Some("harnesses"), 4) => round::<Harness>(bytes),
        ("data", Some("devices"), _) => round::<BTreeMap<String, DeviceData>>(bytes),
        ("data", Some("strips"), _) => round::<BTreeMap<String, StripData>>(bytes),
        ("data", Some("plugs"), _) => round::<BTreeMap<String, PlugData>>(bytes),
        ("data", Some("plc_cards"), _) => round::<BTreeMap<String, PlcCard>>(bytes),
        _ => None,
    }
}

/// The canonical text of the file at `path` (relative to the project folder); an error if it is not
/// JSON.
pub fn format(path: &str, bytes: &[u8]) -> Result<Vec<u8>, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| tr_fmt!("Not a valid project file: {}", e))?;
    match through_type(path, bytes) {
        Some(typed) => Ok(typed),
        None => canonical::text(text).map(String::into_bytes),
    }
}

// ---- text positions

struct Lines(Vec<usize>);

impl Lines {
    fn of(text: &str) -> Lines {
        Lines(std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect())
    }

    /// The 1-based line of a byte offset.
    fn at(&self, offset: usize) -> usize {
        self.0.partition_point(|start| *start <= offset)
    }

    fn of_text(&self, text: &str, needle: &str) -> usize {
        text.find(needle).map_or(1, |at| self.at(at))
    }
}

/// An `id` key of the text: where it is, its token (a string with its quotes, or a number) and
/// whether the object holds nothing else, which makes it a reference.
struct IdUse {
    at: usize,
    token: String,
    reference: bool,
}

impl IdUse {
    /// The id of the token if it is one: `"client.counter"` or a number of layout 1.
    fn id(&self) -> Option<u64> {
        match self.token.strip_prefix('"') {
            Some(text) => canonical::parse_id(text.strip_suffix('"')?),
            None => self.token.parse::<u64>().ok().filter(|id| id >> 63 == 0),
        }
    }
}

fn id_uses(text: &str) -> Vec<IdUse> {
    let bytes = text.as_bytes();
    let blank = |mut at: usize| {
        while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        at
    };
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(found) = text[from..].find("\"id\"") {
        let at = from + found;
        from = at + 4;
        let prev = bytes[..at].iter().rev().find(|b| !b.is_ascii_whitespace()).copied();
        if !matches!(prev, Some(b'{' | b',')) {
            continue;
        }
        let colon = blank(from);
        if bytes.get(colon) != Some(&b':') {
            continue;
        }
        let start = blank(colon + 1);
        let end = if bytes.get(start) == Some(&b'"') {
            let mut end = start + 1;
            while end < bytes.len() && bytes[end] != b'"' {
                end += if bytes[end] == b'\\' { 2 } else { 1 };
            }
            (end + 1).min(bytes.len())
        } else {
            start + bytes[start..].iter().position(|b| b",]} \t\r\n".contains(b)).unwrap_or(bytes.len() - start)
        };
        out.push(IdUse { at, token: text[start..end].to_string(), reference: prev == Some(b'{') && bytes.get(blank(end)) == Some(&b'}') });
    }
    out
}

/// A JSON object with its entries in file order, duplicate keys included.
struct Entries(Vec<(String, Value)>);

impl<'de> Deserialize<'de> for Entries {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Entries, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Entries;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Entries, A::Error> {
                let mut out = Vec::new();
                while let Some(entry) = map.next_entry::<String, Value>()? {
                    out.push(entry);
                }
                Ok(Entries(out))
            }
        }
        d.deserialize_map(V)
    }
}

/// The project fields the index holds itself.
#[derive(Deserialize)]
struct IndexProject {
    #[allow(dead_code)]
    #[serde(default)]
    project: Project,
}

/// A part file: the record is the `item`.
#[derive(Deserialize)]
struct PartFile {
    #[allow(dead_code)]
    #[serde(default)]
    item: Part,
}

#[derive(Deserialize)]
struct Client {
    #[allow(dead_code)]
    computer: String,
}

// ---- check

/// The first line (from 1) with a conflict marker of git: a merge left half done. No line
/// of a JSON file can begin so, whatever the text.
pub fn conflict_line(text: &str) -> Option<usize> {
    text.lines().position(|l| l.starts_with("<<<<<<< ") || l.starts_with(">>>>>>> ") || l == "=======").map(|i| i + 1)
}

/// The problems of the files, by file and line.
pub fn check(files: &Files) -> Vec<Finding> {
    let mut c = Checker { files, out: Vec::new(), defined: BTreeMap::new(), refs: Vec::new(), clients: BTreeMap::new(), parts: BTreeMap::new(), tags: BTreeMap::new(), names: BTreeSet::new(), sizes: BTreeMap::new() };
    for (path, bytes) in files {
        if path.ends_with(".json") {
            c.file(path, bytes);
        }
    }
    c.finish();
    let mut out = c.out;
    if out.is_empty() {
        let mut joinable = files.clone();
        if let Some(index) = files.get(INDEX_FILE).filter(|_| !files.contains_key(INDEX)) {
            joinable.insert(INDEX.into(), index.clone());
        }
        if let Err(message) = super::join(&joinable) {
            out.push(Finding { file: INDEX_FILE.into(), line: 0, message });
        }
    }
    out.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    out
}

struct Checker<'a> {
    files: &'a Files,
    out: Vec<Finding>,
    /// Ids defined by the objects of the files, with the first place.
    defined: BTreeMap<u64, (String, usize)>,
    /// References to objects by id, with their place.
    refs: Vec<(u64, String, usize)>,
    /// Client numbers used by ids, with the first place.
    clients: BTreeMap<u16, (String, usize)>,
    parts: BTreeMap<String, (String, usize)>,
    tags: BTreeMap<(String, String), (String, usize)>,
    /// Ids of the names table of the index.
    names: BTreeSet<u64>,
    sizes: BTreeMap<String, u64>,
}

/// The kinds of records with a file each, keyed by tag.
const MAPS: [&str; 4] = ["devices", "strips", "plugs", "plc_cards"];
const GROUPS: [&str; 2] = ["cables", "harnesses"];

fn typed<T: DeserializeOwned>(bytes: &[u8]) -> Result<(), serde_json::Error> {
    serde_json::from_slice::<T>(&canonical::plain(bytes)).map(|_| ())
}

impl Checker<'_> {
    fn add(&mut self, file: &str, line: usize, message: String) {
        self.out.push(Finding { file: file.into(), line, message });
    }

    fn bad(&mut self, file: &str, e: &serde_json::Error) {
        self.add(file, e.line(), tr_fmt!("Not a valid project file: {}", e));
    }

    fn file(&mut self, path: &str, bytes: &[u8]) {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return self.add(path, 0, tr_fmt!("Not a valid project file: {}", "UTF-8"));
        };
        if let Some(line) = conflict_line(text) {
            return self.add(path, line, tr("A merge was left unfinished (conflict marker)").to_string());
        }
        let lines = Lines::of(text);
        let plain = canonical::plain(bytes);
        let value: Value = match serde_json::from_slice(&plain) {
            Ok(value) => value,
            Err(e) => return self.bad(path, &e),
        };
        let parts: Vec<&str> = path.split('/').collect();
        let index = path == INDEX_FILE || path == INDEX;
        // Ids are checked where the project's own objects are written.
        let ids = index || parts[0] == "pages" || (parts[0] == "data" && (parts.get(1).is_some_and(|k| GROUPS.contains(k)) || path == "data/structures.json"));
        if ids {
            // Elsewhere an `id` can be a text of a record (a node of a harness is "N1").
            self.ids(path, text, &lines, index || parts[0] == "pages");
        }
        if index {
            return self.index(path, bytes, text, &lines, &value);
        }
        match (parts[0], parts.get(1).copied()) {
            ("pages", _) if parts.len() == 2 && parts[1].ends_with(super::page::GRAPHICS_END) => self.graphics(path, bytes, &parts[1][..parts[1].len() - super::page::GRAPHICS_END.len()]),
            ("pages", _) if parts.len() == 2 => self.page(path, bytes, &parts[1][..parts[1].len() - 5], text, &lines),
            ("data", Some(kind)) if GROUPS.contains(&kind) && parts.len() == 3 => self.group(path, bytes, kind, parts[2], text, &lines),
            ("data", Some(kind)) if GROUPS.contains(&kind) && parts.len() == 4 => {
                let result = if kind == "cables" { typed::<Cable>(bytes) } else { typed::<Harness>(bytes) };
                if let Err(e) = result {
                    self.bad(path, &e);
                }
            }
            ("data", Some(kind)) if MAPS.contains(&kind) => self.map(path, bytes, kind, text, &lines),
            ("data", Some(field)) if parts.len() == 2 && super::RULES.iter().any(|(n, r)| field.strip_suffix(".json") == Some(*n) && *r == super::Rule::Whole) => {
                // The field alone, read as the project does; the wrapper has no line end.
                let wrapped = [format!("{{\"{}\":", &field[..field.len() - 5]).as_bytes(), &plain, b"}"].concat();
                if let Err(e) = serde_json::from_slice::<Project>(&wrapped) {
                    self.bad(path, &e);
                }
            }
            ("data", Some("parts")) => self.part(path, bytes, &value, text, &lines),
            ("data", Some("clients")) if parts.len() == 3 => {
                if let Err(e) = typed::<Client>(bytes) {
                    self.bad(path, &e);
                }
            }
            _ => {}
        }
    }

    fn ids(&mut self, path: &str, text: &str, lines: &Lines, strict: bool) {
        let index = path == INDEX_FILE || path == INDEX;
        for u in id_uses(text) {
            let line = lines.at(u.at);
            let Some(id) = u.id() else {
                if strict {
                    self.add(path, line, tr_fmt!("The ID {} is malformed: it is written client.counter, like 0.17", u.token));
                }
                continue;
            };
            self.clients.entry(client_of(id)).or_insert_with(|| (path.to_string(), line));
            if index {
                self.names.insert(id);
            } else if u.reference {
                self.refs.push((id, path.to_string(), line));
            } else if let Some((file, first)) = self.defined.get(&id).cloned() {
                self.add(path, line, tr_fmt!("{} is defined twice: also in {}:{}", name_of(id), file, first));
            } else {
                self.defined.insert(id, (path.to_string(), line));
            }
        }
    }

    fn index(&mut self, path: &str, bytes: &[u8], text: &str, lines: &Lines, value: &Value) {
        let index = match serde_json::from_slice::<Index>(&canonical::plain(bytes)) {
            Ok(index) => index,
            Err(e) => return self.bad(path, &e),
        };
        if let Err(message) = super::check_layout(index.layout) {
            self.add(path, 1, message);
        }
        if let Err(e) = typed::<IndexProject>(bytes) {
            return self.bad(path, &e);
        }
        let from = text.find("\"pages\"").unwrap_or(0);
        for stem in &index.pages {
            let page = format!("pages/{stem}.json");
            if !self.files.contains_key(&page) {
                let line = text[from..].find(&format!("\"{stem}\"")).map_or(1, |at| lines.at(from + at));
                self.add(path, line, tr_fmt!("The record refers to {}, which does not exist", page));
            }
        }
        if let Some(sizes) = value.get("project").and_then(|p| p.get("group_sizes")).and_then(Value::as_object) {
            self.sizes = sizes.iter().filter_map(|(k, v)| Some((k.clone(), v.as_u64()?))).collect();
        }
    }

    fn page(&mut self, path: &str, bytes: &[u8], stem: &str, text: &str, lines: &Lines) {
        if let Err(e) = typed::<Page>(bytes) {
            return self.bad(path, &e);
        }
        let own = id_uses(text).into_iter().find(|u| !u.reference).and_then(|u| u.id());
        if let Some(id) = own.filter(|id| id.to_string() != stem) {
            self.add(path, lines.of_text(text, "\"id\""), tr_fmt!("The record {} is in the wrong file: it belongs in {}", name_of(id), format!("pages/{id}.json")));
        }
    }

    /// The graphics file of a page holds the page's drawn objects, not the page itself.
    fn graphics(&mut self, path: &str, bytes: &[u8], stem: &str) {
        if let Err(e) = typed::<Page>(bytes) {
            return self.bad(path, &e);
        }
        let page = format!("pages/{stem}.json");
        if !self.files.contains_key(&page) {
            self.add(path, 1, tr_fmt!("The record refers to {}, which does not exist", page));
        }
    }

    fn group(&mut self, path: &str, bytes: &[u8], kind: &str, name: &str, text: &str, lines: &Lines) {
        if name == "order.json" {
            return;
        }
        let result = match kind {
            "cables" => typed::<BTreeMap<String, Cable>>(bytes),
            _ => typed::<BTreeMap<String, Harness>>(bytes),
        };
        if let Err(e) = result {
            return self.bad(path, &e);
        }
        let Ok(Entries(entries)) = serde_json::from_slice::<Entries>(&canonical::plain(bytes)) else { return };
        let size = self.sizes.get(kind).copied().filter(|n| matches!(n, 1 | 16 | 64 | 256)).unwrap_or(group::SIZE);
        let mut seen = BTreeSet::new();
        for (key, record) in entries {
            let line = lines.of_text(text, &format!("\"{key}\""));
            let Some(id) = canonical::parse_id(&key) else {
                self.add(path, line, tr_fmt!("The ID {} is malformed: it is written client.counter, like 0.17", key));
                continue;
            };
            if !seen.insert(id) {
                let first = text.find(&format!("\"{key}\"")).map_or(1, |at| lines.at(at));
                self.add(path, text.rfind(&format!("\"{key}\"")).map_or(1, |at| lines.at(at)), tr_fmt!("{} is defined twice: also in {}:{}", key, path, first));
            }
            if record.get("id").and_then(Value::as_u64).is_some_and(|own| own != id) {
                self.add(path, line, tr_fmt!("The record {} is in the wrong file: it belongs in {}", key, group::own_path(&format!("data/{kind}"), id)));
            }
            let (own, grouped) = (group::own_path(&format!("data/{kind}"), id), group::group_path(&format!("data/{kind}"), id, size));
            if path != own && path != grouped {
                self.add(path, line, tr_fmt!("The record {} is in the wrong file: it belongs in {}", key, grouped));
            }
        }
    }

    fn map(&mut self, path: &str, bytes: &[u8], kind: &str, text: &str, lines: &Lines) {
        let result = match kind {
            "devices" => typed::<BTreeMap<String, DeviceData>>(bytes),
            "strips" => typed::<BTreeMap<String, StripData>>(bytes),
            "plugs" => typed::<BTreeMap<String, PlugData>>(bytes),
            _ => typed::<BTreeMap<String, PlcCard>>(bytes),
        };
        if let Err(e) = result {
            return self.bad(path, &e);
        }
        let Ok(Entries(entries)) = serde_json::from_slice::<Entries>(&canonical::plain(bytes)) else { return };
        let folder = format!("data/{kind}");
        for (tag, _) in entries {
            let line = lines.of_text(text, &serde_json::to_string(&tag).unwrap_or_default());
            let expected = super::record_path(&folder, &super::file_stem(&tag), true);
            if expected != path {
                self.add(path, line, tr_fmt!("The record {} is in the wrong file: it belongs in {}", tag, expected));
            }
            if let Some((file, first)) = self.tags.insert((kind.to_string(), tag.clone()), (path.to_string(), line)) {
                self.add(path, line, tr_fmt!("{} is defined twice: also in {}:{}", tag, file, first));
            }
        }
    }

    fn part(&mut self, path: &str, bytes: &[u8], value: &Value, text: &str, lines: &Lines) {
        if path.ends_with("/order.json") {
            return;
        }
        let current = value.get("kind").and_then(Value::as_str) == Some("part");
        if let Err(e) = if current { typed::<PartFile>(bytes) } else { typed::<Part>(bytes) } {
            return self.bad(path, &e);
        }
        if !current {
            return;
        }
        let Some(number) = value.get("key").and_then(Value::as_str) else {
            return self.add(path, 1, tr_fmt!("Not a valid project file: {}", "key"));
        };
        let line = lines.of_text(text, "\"key\"");
        if parts::path(number) != path {
            self.add(path, line, tr_fmt!("The record {} is in the wrong file: it belongs in {}", number, parts::path(number)));
        }
        if let Some((file, first)) = self.parts.insert(number.to_string(), (path.to_string(), line)) {
            self.add(path, line, tr_fmt!("{} is defined twice: also in {}:{}", number, file, first));
        }
    }

    fn finish(&mut self) {
        for (id, file, line) in std::mem::take(&mut self.refs) {
            if !self.defined.contains_key(&id) && !self.names.contains(&id) {
                self.add(&file, line, tr_fmt!("The record refers to {}, which does not exist", name_of(id)));
            }
        }
        for (client, (file, line)) in std::mem::take(&mut self.clients) {
            let client_file = format!("data/clients/{client}.json");
            if !self.files.contains_key(&client_file) {
                self.add(&file, line, tr_fmt!("Client number {} has no client file {}", client, client_file));
            }
        }
        for (path, bytes) in self.files {
            let Some(name) = path.strip_prefix("data/").and_then(|p| p.strip_suffix("/order.json")) else { continue };
            let Ok(list) = serde_json::from_slice::<Vec<String>>(bytes) else { continue };
            let known: BTreeSet<String> = match name {
                n if GROUPS.contains(&n) => self.files.iter().filter(|(p, _)| p.starts_with(&format!("data/{n}/")) && !p.ends_with("order.json")).filter_map(|(_, b)| serde_json::from_slice::<Entries>(&canonical::plain(b)).ok()).flat_map(|e| e.0.into_iter().map(|(k, _)| k)).collect(),
                _ => continue,
            };
            let text = String::from_utf8_lossy(bytes);
            let lines = Lines::of(&text);
            for entry in list.iter().filter(|e| !known.contains(*e)) {
                self.out.push(Finding { file: path.clone(), line: lines.of_text(&text, &format!("\"{entry}\"")), message: tr_fmt!("The record refers to {}, which does not exist", entry) });
            }
        }
    }
}

/// An id as written in the files.
fn name_of(id: u64) -> String {
    format!("{}.{}", client_of(id), crate::objectid::counter_of(id))
}

// ---- resolved views

/// The names of the objects of the files by id: the first of `name`, `tag`, `text`, `label`, `sym`
/// of the object that holds the id, or the field it is in.
fn names(files: &Files) -> BTreeMap<u64, String> {
    fn walk(value: &Value, field: &str, out: &mut BTreeMap<u64, String>) {
        match value {
            Value::Object(map) => {
                let id = map.get("id").and_then(|id| id.as_str().and_then(canonical::parse_id).or_else(|| id.as_u64()));
                if let Some(id) = id.filter(|_| map.len() > 1) {
                    let label = ["name", "tag", "text", "label", "sym"].iter().find_map(|k| map.get(*k)?.as_str().filter(|s| !s.is_empty()));
                    out.entry(id).or_insert_with(|| label.map_or_else(|| field.to_string(), str::to_string));
                }
                for (key, v) in map {
                    walk(v, key, out);
                }
            }
            Value::Array(items) => items.iter().for_each(|v| walk(v, field, out)),
            _ => {}
        }
    }
    let mut out = BTreeMap::new();
    // The names table first: it names every object it lists.
    let mut ordered: Vec<(&String, &Vec<u8>)> = files.iter().collect();
    ordered.sort_by_key(|(path, _)| !(path.as_str() == INDEX_FILE || path.as_str() == INDEX));
    for (path, bytes) in ordered {
        if path.ends_with(".json") {
            if let Ok(value) = serde_json::from_slice::<Value>(&canonical::plain(bytes)) {
                walk(&value, "", &mut out);
            }
        }
    }
    out
}

/// The text with every id followed, on its line, by the name it refers to.
fn annotate(text: &str, names: &BTreeMap<u64, String>) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for line in text.lines() {
        out.push_str(line);
        let mut notes = Vec::new();
        let bytes = line.as_bytes();
        let mut at = 0;
        while let Some(open) = line[at..].find('"') {
            let start = at + open + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end] != b'"' {
                end += if bytes[end] == b'\\' { 2 } else { 1 };
            }
            let end = end.min(bytes.len());
            // A text of an object (a page named `4.1`) is not an id, whatever it looks like.
            let before = line[..start - 1].trim_end();
            let text = ["\"name\":", "\"tag\":", "\"text\":", "\"label\":", "\"description\":"].iter().any(|k| before.ends_with(k));
            // A text that only looks like an id (a version `1.0`) is left alone unless it is an object or an `id`.
            let known = |id: &u64| names.contains_key(id) || before.ends_with("\"id\":");
            if let Some(id) = line.get(start..end).and_then(canonical::parse_id).filter(|id| !text && known(id)) {
                notes.push(format!("{} = {}", name_of(id), names.get(&id).map_or("?", String::as_str)));
            }
            at = end + 1;
            if at >= bytes.len() {
                break;
            }
        }
        if !notes.is_empty() {
            out.push_str("  // ");
            out.push_str(&notes.join("; "));
        }
        out.push('\n');
    }
    out
}

/// The file with every id followed by its name.
pub fn show(files: &Files, path: &str) -> Result<String, String> {
    let bytes = files.get(path).ok_or_else(|| tr_fmt!("The project file {} is missing", path))?;
    let text = std::str::from_utf8(bytes).map_err(|e| tr_fmt!("Not a valid project file: {}", e))?;
    Ok(annotate(text, &names(files)))
}

/// A place of a device: the file and line, and the record there, resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub file: String,
    pub line: usize,
    pub record: String,
}

/// The objects (`{` to `}`) of a text as byte ranges.
fn objects(text: &str) -> Vec<(usize, usize)> {
    let (mut out, mut open) = (Vec::new(), Vec::new());
    let (mut quoted, mut skip) = (false, false);
    for (i, b) in text.bytes().enumerate() {
        match (quoted, b) {
            (true, _) if skip => skip = false,
            (true, b'\\') => skip = true,
            (true, b'"') => quoted = false,
            (true, _) => {}
            (false, b'"') => quoted = true,
            (false, b'{') => open.push(i),
            (false, b'}') => {
                if let Some(start) = open.pop() {
                    out.push((start, i + 1));
                }
            }
            _ => {}
        }
    }
    out
}

/// Where the device with this full tag is: its record in the data files (the key of a record) and
/// the symbols and cables that carry the tag.
pub fn find_device(files: &Files, tag: &str) -> Vec<Hit> {
    let quoted = serde_json::to_string(tag).unwrap_or_default();
    let names = names(files);
    let mut hits = Vec::new();
    for (path, bytes) in files {
        let Ok(text) = std::str::from_utf8(bytes) else { continue };
        if !text.contains(&quoted) || !is_project_file(path) || path == INDEX_FILE {
            continue;
        }
        let (lines, objects) = (Lines::of(text), objects(text));
        for (at, _) in text.match_indices(&quoted) {
            let after = text[at + quoted.len()..].trim_start();
            let before = text[..at].trim_end();
            let range = if after.starts_with(':') && path.starts_with("data/") {
                // The key of a record: its value.
                let from = at + quoted.len() + text[at + quoted.len()..].find('{').unwrap_or(0);
                objects.iter().find(|(start, _)| *start == from).copied()
            } else if before.ends_with("\"tag\":") {
                objects.iter().filter(|(start, end)| *start < at && at < *end).max_by_key(|(start, _)| *start).copied()
            } else {
                None
            };
            if let Some((start, end)) = range {
                hits.push(Hit { file: path.clone(), line: lines.at(at), record: annotate(&text[start..end], &names) });
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests;
