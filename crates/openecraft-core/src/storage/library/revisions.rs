//! Content hashes and revisions of library items (roadmap 3.13). The hash of an item is the BLAKE3 hash of its
//! content in the canonical form (the `item` of its file, never its ID), so equal items have equal hashes in every
//! project. Nothing of it is in the item file: every change of an item is a line of the folder's history,
//! `history/library/<day>.jsonl` (one JSON object per line, one file per UTC day, committed to git), with the new
//! hash, the hash it was made from, the time, the author and the front end. A sync of items takes an incoming copy
//! only when it is not older than the one in place ([`compare`]). shortcut: the folder's `history/` of 3.15 does not
//! exist yet, so only library items have lines there; a rename of an item key starts a new line of revisions.

use super::{is_file, Envelope};
use crate::storage::canonical::{file as line, plain};
use crate::storage::{self, Files};
use serde::{Deserialize, Serialize};

/// The folder of the history files of library items.
pub const DIR: &str = "history/library";

/// One revision of an item.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// The standard of the item (`general` for the items every project has).
    #[serde(default = "general", skip_serializing_if = "is_general")]
    pub standard: String,
    pub kind: String,
    pub key: String,
    /// The hash of the content after the change.
    pub hash: String,
    /// The hash it was made from (none: the item was new).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous: Option<String>,
    /// Unix seconds.
    pub changed: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub front_end: Option<String>,
    /// The item was removed: `hash` is empty and `previous` is the hash it had. A sync does not bring it back from
    /// a copy that has this hash in its history.
    #[serde(default, skip_serializing_if = "is_false")]
    pub removed: bool,
}

fn general() -> String {
    super::STANDARD.into()
}

fn is_general(s: &str) -> bool {
    s == super::STANDARD
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// The standard, the kind, the key and the content hash of an item file (a library file or a part file); none for any other file.
pub fn identify(path: &str, content: &[u8]) -> Option<(String, String, String, String)> {
    if !(is_file(path) && !path.ends_with(".order.json") || path.starts_with("data/parts/")) {
        return None;
    }
    let envelope: Envelope = serde_json::from_slice(&plain(content)).ok()?;
    let hash = storage::hash(&line(&envelope.item).ok()?);
    Some((envelope.standard, envelope.kind, envelope.key, hash))
}

/// The entries of the files of `history/library/`, oldest first (the files are named by day); a line that is not an
/// entry is skipped.
pub fn read(files: &Files) -> Vec<Entry> {
    let mut entries = Vec::new();
    for (_, content) in files.range(format!("{DIR}/")..).take_while(|(p, _)| p.starts_with(&format!("{DIR}/"))) {
        entries.extend(String::from_utf8_lossy(content).lines().filter_map(|l| serde_json::from_str::<Entry>(l).ok()));
    }
    entries
}

/// The revisions of one item, oldest first.
pub fn of<'a>(entries: &'a [Entry], standard: &str, kind: &str, key: &str) -> Vec<&'a Entry> {
    entries.iter().filter(|e| e.standard == standard && e.kind == kind && e.key == key).collect()
}

/// The lines for the item files `new` that differ in content from `old(path)`: the item is new or changed.
pub fn changes(new: &Files, old: &dyn Fn(&str) -> Option<Vec<u8>>, now: u64, author: Option<String>, front_end: Option<String>) -> Vec<Entry> {
    let mut out = Vec::new();
    for (path, content) in new {
        let Some((standard, kind, key, hash)) = identify(path, content) else { continue };
        let before = old(path).and_then(|bytes| identify(path, &bytes)).map(|(.., hash)| hash);
        if before.as_ref() != Some(&hash) {
            out.push(Entry { standard, kind, key, hash, previous: before, changed: now, author: author.clone(), front_end: front_end.clone(), removed: false });
        }
    }
    out
}

/// The path of the history file of the day of `secs` (UTC).
pub fn day_path(secs: u64) -> String {
    // Days since 1970-01-01 to a calendar day (Howard Hinnant's algorithm).
    let z = (secs / 86400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{DIR}/{year:04}-{month:02}-{day:02}.jsonl")
}

/// The entries as the lines to append to a history file.
pub fn lines(entries: &[Entry]) -> String {
    entries.iter().filter_map(|e| serde_json::to_string(e).ok()).map(|l| l + "\n").collect()
}

/// How an incoming copy of an item relates to the one in place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// The same content.
    Same,
    /// The one in place is an older revision of the incoming copy.
    Newer,
    /// The incoming copy is an older revision of the one in place.
    Older,
    /// Both were changed: the incoming copy has the later date.
    DivergedNewer,
    /// Both were changed: the one in place has the later date, or the dates are equal.
    DivergedOlder,
    /// One side has no history to tell (an item from outside).
    Unknown,
}

impl Order {
    /// The incoming copy replaces the one in place.
    pub fn takes(self) -> bool {
        matches!(self, Order::Newer | Order::DivergedNewer)
    }
}

/// Compares an incoming copy (`hash`, with its entries) with the one in place (`have`, with its entries), as the
/// table of `docs/architecture/storage.md` ("Hash and date together"): by the revisions first, by the dates of the
/// last revisions when neither hash is in the other's history.
pub fn compare(have: &str, have_log: &[&Entry], incoming: &str, incoming_log: &[&Entry]) -> Order {
    let known = |log: &[&Entry], hash: &str| log.iter().any(|e| e.hash == hash || e.previous.as_deref() == Some(hash));
    if have == incoming {
        Order::Same
    } else if known(have_log, incoming) {
        Order::Older
    } else if known(incoming_log, have) {
        Order::Newer
    } else {
        let date = |log: &[&Entry], hash: &str| log.iter().filter(|e| e.hash == hash).map(|e| e.changed).max();
        match (date(have_log, have), date(incoming_log, incoming)) {
            (Some(a), Some(b)) if b > a => Order::DivergedNewer,
            (Some(_), Some(_)) => Order::DivergedOlder,
            _ => Order::Unknown,
        }
    }
}

#[cfg(test)]
mod tests;
