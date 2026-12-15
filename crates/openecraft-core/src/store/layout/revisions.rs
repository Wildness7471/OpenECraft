//! Revisions of library items in a project folder (roadmap 3.13): every save and commit appends a line to
//! `history/library/<day>.jsonl` for each item whose content changed ([`library::revisions`]),
//! [`ProjectFolder::library_revisions`] lists the items with their hashes and revisions, and
//! [`ProjectFolder::sync_library`] takes the items of another folder (a master library, a colleague's project) over
//! without ever replacing an item by an older copy of it.

use super::*;
use library::revisions::{self as rev, Entry, Order};

/// One item of the folder with its content hash and its revisions, oldest first.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ItemRevisions {
    pub kind: String,
    pub key: String,
    pub path: String,
    pub hash: String,
    pub revisions: Vec<Entry>,
}

/// An incoming item that was not taken, and how it relates to the item in place.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Skipped {
    pub kind: String,
    pub key: String,
    pub reason: &'static str,
}

/// What [`ProjectFolder::sync_library`] did, as `kind/key` of the items.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Synced {
    pub added: Vec<String>,
    pub replaced: Vec<String>,
    pub skipped: Vec<Skipped>,
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The author (the user name of the computer) and the front end (the program) of a change, where known.
fn who() -> (Option<String>, Option<String>) {
    let author = ["USERNAME", "USER"].iter().find_map(|v| std::env::var(v).ok()).filter(|a| !a.is_empty());
    let front_end = std::env::current_exe().ok().and_then(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()));
    (author, front_end)
}

fn reason(order: Order) -> &'static str {
    match order {
        Order::Same => "same",
        Order::Older => "older revision",
        Order::DivergedOlder => "changed on both sides, the copy in place is newer",
        Order::Unknown => "no history to tell which is newer",
        Order::Newer | Order::DivergedNewer => "newer",
    }
}

/// The history entries and the item files (library and parts) of a project folder.
fn read_folder(dir: &Path) -> (Vec<Entry>, Files) {
    let history: Files = walk(&dir.join("history").join("library")).iter().filter_map(|p| Some((rel_path(dir, p), fs::read(p).ok()?))).collect();
    let mut items = Files::new();
    for top in [LIBRARY, "data/parts"] {
        for path in walk(&dir.join(top)) {
            let rel = rel_path(dir, &path);
            if let Some(content) = fs::read(&path).ok().filter(|c| rev::identify(&rel, c).is_some()) {
                items.insert(rel, content);
            }
        }
    }
    (rev::read(&history), items)
}

impl ProjectFolder {
    /// Appends the entries of `new` to the history file of today.
    fn append_history(&self, entries: &[Entry], at: u64) -> Result<(), String> {
        if entries.is_empty() {
            return Ok(());
        }
        let path = self.dir().join(rev::day_path(at));
        let mut text = fs::read(&path).unwrap_or_default();
        text.extend(rev::lines(entries).into_bytes());
        write_atomic(&path, &text)
    }

    /// Records a revision for every item file of `files` that differs from the one on disk.
    pub(super) fn record_revisions(&self, files: &Files) -> Result<(), String> {
        let dir = self.dir();
        let at = now();
        let (author, front_end) = who();
        let entries = rev::changes(files, &|path| fs::read(dir.join(disk_name(path))).ok(), at, author, front_end);
        self.append_history(&entries, at)
    }

    /// The items of the folder with their content hashes and revisions.
    pub fn library_revisions(&self) -> Result<Vec<ItemRevisions>, String> {
        let (history, items) = read_folder(self.dir());
        let mut out: Vec<ItemRevisions> = items
            .iter()
            .filter_map(|(path, content)| {
                let (kind, key, hash) = rev::identify(path, content)?;
                let revisions = rev::of(&history, &kind, &key).into_iter().cloned().collect();
                Some(ItemRevisions { kind, key, path: path.clone(), hash, revisions })
            })
            .collect();
        out.sort_by(|a, b| (&a.kind, &a.key).cmp(&(&b.kind, &b.key)));
        Ok(out)
    }

    /// Takes the items of the project folder (or master library of the same layout) `source` over: a new item is
    /// added; one in place is replaced only by a newer revision of it (by the revisions, otherwise by the date of
    /// the last one). An older copy, the same item and one without a history to tell are left and reported. The
    /// revisions of the taken items come along. Read the project again afterwards.
    pub fn sync_library(&self, source: &Path) -> Result<Synced, String> {
        let dir = self.dir();
        let source = if fs::is_file(source) { folder_of(source) } else { source };
        let (have_log, have) = read_folder(dir);
        let (incoming_log, incoming) = read_folder(source);
        let at = now();
        let (author, front_end) = who();
        let mut synced = Synced::default();
        let mut files = Files::new();
        let mut entries: Vec<Entry> = Vec::new();
        for (path, content) in &incoming {
            let Some((kind, key, hash)) = rev::identify(path, content) else { continue };
            let item = format!("{kind}/{key}");
            let log = rev::of(&incoming_log, &kind, &key);
            let current = have.get(path).and_then(|c| rev::identify(path, c)).map(|(_, _, h)| h);
            let previous = match &current {
                None => None,
                Some(current) => {
                    let order = rev::compare(current, &rev::of(&have_log, &kind, &key), &hash, &log);
                    if order == Order::Same {
                        continue;
                    }
                    if !order.takes() {
                        synced.skipped.push(Skipped { kind, key, reason: reason(order) });
                        continue;
                    }
                    Some(current.clone())
                }
            };
            let mut taken: Vec<Entry> = log.into_iter().filter(|e| !have_log.contains(e)).cloned().collect();
            if !taken.iter().any(|e| e.hash == hash) {
                taken.push(Entry { kind, key, hash, previous: previous.clone(), changed: at, author: author.clone(), front_end: front_end.clone() });
            }
            entries.extend(taken);
            files.insert(path.clone(), content.clone());
            if previous.is_some() { synced.replaced.push(item) } else { synced.added.push(item) }
        }
        if files.is_empty() {
            return Ok(synced);
        }
        self.keep_ids(&mut files)?;
        let layout = layout_of(files.keys());
        if layout > self.manifest.layout {
            self.stamp(layout)?;
        }
        let mut seen = SEEN.lock().ok().and_then(|all| all.get(&self.manifest_path).cloned()).unwrap_or_else(|| hash_disk(dir));
        let mut saved = Saved::default();
        self.append_history(&entries, at)?;
        for (name, content) in &files {
            write_file(dir, name, content, &mut seen, &mut saved)?;
        }
        integrity::record(dir, &seen);
        remember(&self.manifest_path, seen);
        Ok(synced)
    }
}

#[cfg(test)]
mod tests;
