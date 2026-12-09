//! Records with an `id` grouped into files by id (cables and harnesses; plan 3.25).
//!
//! A group file `data/<kind>/<client>.<first>-<last>.json` is a JSON object keyed by the id
//! (`"client.counter"`), one record after the other: it holds the ids of one client whose counter
//! lies in the aligned block `first..=last` (the size of the block is the group size of the kind,
//! 16 unless the project names another in its `group_sizes`: 1, 16, 64 or 256). The path follows
//! from the id and the size, so a record never changes file by an edit. A record above
//! [`LIMIT`] bytes in the canonical form leaves its group for a file of its own,
//! `data/<kind>/<client>.<counter>.json` (the same object with one record), and comes back below
//! [`BACK`]: between the two it stays where it is (`known` tells which files exist), so a record
//! at the limit does not flap. Group size 1 is a file per record.
//!
//! Folders written before (one bare record per file in `data/<kind>/<x>/<id>.json`) are read as
//! well; [`legacy_paths`] names those files, a first commit writes the groups and removes them.

use super::{canonical, parse, records, Fields, Files, Raw};
use crate::model::extra::Extra;
use crate::objectid::{client_of, counter_of};
use serde_json::value::RawValue;
use std::collections::{BTreeMap, BTreeSet};

/// A record above this many bytes (canonical form) gets a file of its own.
pub const LIMIT: usize = 64 * 1024;
/// An own file shrunk below this goes back into its group.
pub const BACK: usize = 48 * 1024;
/// Records per group file unless the project says otherwise.
pub const SIZE: u64 = 16;

/// The group size of a kind: the project's `group_sizes` (a map of kind to size, kept with the
/// fields this version does not know), [`SIZE`] if it names none or one that is not 1, 16, 64 or 256.
pub fn size_of(extra: &Extra, kind: &str) -> u64 {
    extra.get("group_sizes").and_then(|sizes| sizes.get(kind)).and_then(|n| n.as_u64()).filter(|n| matches!(n, 1 | 16 | 64 | 256)).unwrap_or(SIZE)
}

/// The id as written in the files.
fn text(id: u64) -> String {
    format!("{}.{}", client_of(id), counter_of(id))
}

/// The file of the record alone.
pub fn own_path(folder: &str, id: u64) -> String {
    format!("{folder}/{}.json", text(id))
}

/// The file of the group of `id`; for size 1 the file of the record alone.
pub fn group_path(folder: &str, id: u64, size: u64) -> String {
    if size <= 1 {
        return own_path(folder, id);
    }
    let first = counter_of(id) / size * size;
    format!("{folder}/{}.{first}-{}.json", client_of(id), first + size - 1)
}

/// The files `data/<kind>/<x>/<id>.json` of earlier versions for these ids.
pub fn legacy_paths<'a>(kind: &'a str, ids: impl IntoIterator<Item = u64> + 'a) -> impl Iterator<Item = String> + 'a {
    ids.into_iter().map(move |id| super::record_path(&format!("data/{kind}"), &id.to_string(), true))
}

/// The files of the records of a list and the ids in the order of the list; none if `raw` is
/// not a list of records with a unique `id`.
pub(super) fn split(raw: &RawValue, folder: &str, size: u64, known: &dyn Fn(&str) -> bool) -> Option<(Files, Vec<String>)> {
    let list: Vec<&RawValue> = serde_json::from_str(raw.get()).ok()?;
    let mut groups: BTreeMap<String, BTreeMap<String, &RawValue>> = BTreeMap::new();
    let (mut seen, mut order) = (BTreeSet::new(), Vec::new());
    for record in list {
        let fields: BTreeMap<String, &RawValue> = serde_json::from_str(record.get()).ok()?;
        let id: u64 = fields.get("id")?.get().parse().ok()?;
        if !seen.insert(id) {
            return None;
        }
        let (own, group) = (own_path(folder, id), group_path(folder, id, size));
        let alone = if own == group {
            true
        } else {
            let len = canonical::file(&record).ok()?.len();
            len > LIMIT || (len >= BACK && known(&own))
        };
        groups.entry(if alone { own } else { group }).or_default().insert(text(id), record);
        order.push(text(id));
    }
    let mut files = Files::new();
    for (path, records) in groups {
        files.insert(path, canonical::file(&records).ok()?);
    }
    Some((files, order))
}

/// The id of a key of a group file or of an entry of the order (`client.counter`; a number in the
/// order of earlier versions).
fn id_of(text: &str) -> Option<u64> {
    canonical::parse_id(text).or_else(|| text.parse().ok())
}

/// The records of the files of `folder` (groups, files of one record and files of earlier
/// versions): those of `order` first, then the others by id.
pub(super) fn join(files: &Files, folder: &str, order: &[String]) -> Result<Vec<Raw>, String> {
    let prefix = format!("{folder}/");
    let bad = |path: &str, what: &str| openecraft_i18n::tr_fmt!("Not a valid project file: {}", format!("{path}: {what}"));
    let mut by_id: BTreeMap<u64, Raw> = BTreeMap::new();
    let mut legacy = Vec::new();
    for path in records(files, folder) {
        if path[prefix.len()..].contains('/') {
            legacy.push(path);
            continue;
        }
        for (key, record) in parse::<Fields>(files, path)? {
            by_id.insert(id_of(&key).ok_or_else(|| bad(path, &key))?, record);
        }
    }
    for path in legacy {
        let record: Raw = parse(files, path)?;
        let id = serde_json::from_str::<BTreeMap<String, &RawValue>>(record.get()).ok().and_then(|f| f.get("id")?.get().parse().ok()).ok_or_else(|| bad(path, "id"))?;
        by_id.entry(id).or_insert(record);
    }
    let mut out = Vec::with_capacity(by_id.len());
    for id in order.iter().filter_map(|text| id_of(text)) {
        out.extend(by_id.remove(&id));
    }
    out.extend(by_id.into_values());
    Ok(out)
}

#[cfg(test)]
mod tests;
