//! Parts as one file each (`data/parts/<prefix>/<rest>.json`; plan 3.25).
//!
//! The file is the one the library writes for the part ([`library::part_file`]): the part number is
//! written exactly in it (`key` and `item.number`), the file name is only a safe form of it, the same on
//! every system. The prefix is the text before the first `.` of the number (`_` without one), the rest
//! the text after it. Characters no file system allows (`/ \ : * ? " < > |`, control characters) and `%`
//! are written `%` and two hex digits, and so is a trailing dot or space (Windows drops it); the reserved
//! names of Windows get a `%` before them. A number with a lower-case letter, or whose name would pass
//! [`LONG`] characters, gets `~` and 8 hex digits of the BLAKE3 hash of the exact number, so two numbers
//! that differ only in case never share a file on Windows or macOS; a prefix with a lower-case letter gets
//! the hash of the prefix, so that it never shares a folder either. Readers take the number from the file,
//! never from its name.
//!
//! Folders written before are read as well: one bare record per file in `data/parts/<x>/<stem>.json`, or
//! the library files `library/general/part/<stem>.json`. [`legacy_paths`] names them; a first commit
//! writes the new files and removes them.

use super::{file_stem, library, parse, record_path, Fields, Files, Raw};
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::Value;
use std::collections::BTreeMap;

/// A name longer than this (escaped) is shortened and gets the hash.
const LONG: usize = 100;
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// A safe name for `text`; `hashed` gives it the hash of `number` (the exact number) after a `~`.
fn safe(text: &str, hashed: bool, number: &str) -> String {
    // The characters as written, a `%XX` as one.
    let mut tokens: Vec<String> = text
        .chars()
        .map(|c| if c.is_ascii_control() || "/\\:*?\"<>|%".contains(c) { format!("%{:02X}", c as u32) } else { c.to_string() })
        .collect();
    let Some(last) = tokens.last_mut() else { return "%".into() };
    // Windows drops a trailing dot or space of a name, so it is escaped as well.
    if *last == "." || *last == " " {
        *last = format!("%{:02X}", last.as_bytes()[0]);
    }
    let joined = tokens.concat();
    let base = joined.split('.').next().unwrap_or_default().trim_end_matches(' ');
    if RESERVED.iter().any(|r| r.eq_ignore_ascii_case(base)) {
        tokens.insert(0, "%".into());
    }
    let long = tokens.iter().map(|t| t.chars().count()).sum::<usize>() > LONG;
    if hashed || long {
        let mut name = String::new();
        for token in tokens {
            if long && name.chars().count() + token.chars().count() > LONG - 9 {
                break;
            }
            name.push_str(&token);
        }
        return format!("{name}~{}", &super::hash(number.as_bytes())[..8]);
    }
    tokens.concat()
}

/// The path of the file of the part with this exact number.
pub fn path(number: &str) -> String {
    let lower = |text: &str| text.chars().any(char::is_lowercase);
    let (prefix, rest) = number.split_once('.').unwrap_or(("_", number));
    // A real prefix `_` or none is written escaped, so that no number is taken for one without a dot.
    // The folder follows the rule of the name too: prefixes that differ only in case get two folders.
    let folder = match (prefix, number.contains('.')) {
        ("_", true) => "%5F".to_string(),
        ("", _) => "%2E".to_string(),
        _ => safe(prefix, lower(prefix), prefix),
    };
    format!("data/parts/{folder}/{}.json", safe(rest, lower(number), number))
}

/// The files of the parts of a list and their numbers in the order of the list; none if `raw` is not
/// a list of records with a unique `number`.
pub(super) fn split(raw: &RawValue) -> Option<(Files, Vec<String>)> {
    let list: Vec<&RawValue> = serde_json::from_str(raw.get()).ok()?;
    let (mut files, mut order) = (Files::new(), Vec::new());
    for record in list {
        let item: Value = serde_json::from_str(record.get()).ok()?;
        let number = item.get("number")?.as_str()?.to_string();
        if files.insert(path(&number), library::part_file(&number, item).ok()?).is_some() {
            return None;
        }
        order.push(number);
    }
    Some((files, order))
}

/// What a file holds: a part of the library file, or (a folder written before) the bare record.
#[derive(Deserialize)]
struct Found {
    kind: Option<String>,
    item: Option<Raw>,
}

/// The parts of the files of `data/parts/` (`library::restore` put the library files of earlier versions there): those of `order`
/// first (numbers; the stems of earlier versions), then the others by number.
pub(super) fn join(files: &Files, order: &[String]) -> Result<Vec<Raw>, String> {
    let bad = |path: &str, what: &str| openecraft_i18n::tr_fmt!("Not a valid project file: {}", format!("{path}: {what}"));
    let dir = "data/parts/";
    let order_file = format!("{dir}order.json");
    let paths = files.range(dir.to_string()..).take_while(|(p, _)| p.starts_with(dir));
    // The part, and whether its file is of the current layout (it wins over one of an earlier version).
    let mut found: BTreeMap<String, (Raw, bool)> = BTreeMap::new();
    for (path, _) in paths.filter(|(p, _)| p.ends_with(".json") && **p != order_file) {
        let (record, current) = match parse::<Found>(files, path) {
            Ok(Found { kind: Some(kind), item: Some(item) }) if kind == "part" => (item, true),
            _ => (parse::<Raw>(files, path)?, false),
        };
        let fields: Fields = serde_json::from_str(record.get()).map_err(|e| bad(path, &e.to_string()))?;
        let number: String = fields.get("number").and_then(|n| serde_json::from_str(n.get()).ok()).ok_or_else(|| bad(path, "number"))?;
        if current || !found.contains_key(&number) {
            found.insert(number, (record, current));
        }
    }
    let mut at: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, entry) in order.iter().enumerate() {
        at.entry(entry.as_str()).or_insert(i);
    }
    let rank = |number: &str| at.get(number).or_else(|| at.get(file_stem(number).as_str())).copied().unwrap_or(usize::MAX);
    let mut ranked: Vec<(usize, String)> = found.keys().map(|number| (rank(number), number.clone())).collect();
    ranked.sort();
    Ok(ranked.into_iter().filter_map(|(_, number)| found.remove(&number).map(|(record, _)| record)).collect())
}

/// The files of parts as folders written before have them: `data/parts/<x>/<stem>.json`, the library file of
/// each part and the order in the library.
pub fn legacy_paths<'a>(numbers: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut paths: Vec<String> = numbers
        .into_iter()
        .flat_map(|number| {
            let stem = file_stem(number);
            [record_path("data/parts", &stem, true), library::part_library_path(&stem)]
        })
        .collect();
    paths.push(library::part_library_order());
    paths
}

#[cfg(test)]
mod tests;
