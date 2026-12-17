//! Revisions of library items in a project folder (roadmap 3.13): every save and commit appends a line to
//! `history/library/<day>.jsonl` for each item whose content changed ([`library::revisions`]),
//! [`ProjectFolder::library_revisions`] lists the items with their hashes and revisions, and
//! [`ProjectFolder::sync_library`] takes the items of another folder (a master library, a colleague's project) over
//! without ever replacing an item by an older copy of it.

use super::*;
use library::revisions::{self as rev, Order};
pub(super) use library::revisions::Entry;

/// One item of the folder with its content hash and its revisions, oldest first.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ItemRevisions {
    pub standard: String,
    pub kind: String,
    pub key: String,
    pub path: String,
    pub hash: String,
    pub revisions: Vec<Entry>,
}

/// An incoming item that was not taken, and how it relates to the item in place.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Skipped {
    pub standard: String,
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

/// The entry for the item file `rel` (holding `old`) that was removed from the folder.
pub(super) fn removal(rel: &str, old: &[u8]) -> Option<Entry> {
    let (standard, kind, key, hash) = rev::identify(rel, old)?;
    let (author, front_end) = who();
    Some(Entry { standard, kind, key, hash: String::new(), previous: Some(hash), changed: now(), author, front_end, removed: true })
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

    /// The item files of `files` as they are on disk now.
    pub(super) fn items_on_disk(&self, files: &Files) -> Files {
        let dir = self.dir();
        files.iter().filter(|(path, content)| rev::identify(path, content).is_some()).filter_map(|(path, _)| Some((path.clone(), fs::read(dir.join(disk_name(path))).ok()?))).collect()
    }

    /// Records the revisions of the item files of `files` that were written (the disk holds them now and held
    /// `before` something else; a file another program changed was skipped by the save and is no revision), and
    /// the `removed` items.
    pub(super) fn record_revisions(&self, files: &Files, before: &Files, removed: Vec<Entry>) -> Result<(), String> {
        let dir = self.dir();
        let at = now();
        let (author, front_end) = who();
        let written: Files = files.iter().filter(|(path, content)| fs::read(dir.join(disk_name(path))).is_ok_and(|disk| disk == **content)).map(|(p, c)| (p.clone(), c.clone())).collect();
        let mut entries = rev::changes(&written, &|path| before.get(path).cloned(), at, author, front_end);
        entries.extend(removed);
        self.append_history(&entries, at)
    }

    /// The items of the folder with their content hashes and revisions.
    pub fn library_revisions(&self) -> Result<Vec<ItemRevisions>, String> {
        let (history, items) = read_folder(self.dir());
        let mut out: Vec<ItemRevisions> = items
            .iter()
            .filter_map(|(path, content)| {
                let (standard, kind, key, hash) = rev::identify(path, content)?;
                let revisions = rev::of(&history, &standard, &kind, &key).into_iter().cloned().collect();
                Some(ItemRevisions { standard, kind, key, path: path.clone(), hash, revisions })
            })
            .collect();
        out.sort_by(|a, b| (&a.standard, &a.kind, &a.key).cmp(&(&b.standard, &b.kind, &b.key)));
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
        let mut entries: BTreeMap<String, Vec<Entry>> = BTreeMap::new();
        let mut names: BTreeMap<String, (String, bool)> = BTreeMap::new();
        for (path, content) in &incoming {
            let Some((standard, kind, key, hash)) = rev::identify(path, content) else { continue };
            let item = if standard == library::STANDARD { format!("{kind}/{key}") } else { format!("{standard}/{kind}/{key}") };
            let log = rev::of(&incoming_log, &standard, &kind, &key);
            let current = have.get(path).and_then(|c| rev::identify(path, c)).map(|(.., h)| h);
            let previous = match &current {
                None => {
                    // An item removed here stays removed when the copy is one it had (or was made from).
                    let mine = rev::of(&have_log, &standard, &kind, &key);
                    if mine.iter().any(|e| e.removed) && rev::compare("", &mine, &hash, &log) == Order::Older {
                        synced.skipped.push(Skipped { standard, kind, key, reason: "removed here" });
                        continue;
                    }
                    None
                }
                Some(current) => {
                    let order = rev::compare(current, &rev::of(&have_log, &standard, &kind, &key), &hash, &log);
                    if order == Order::Same {
                        continue;
                    }
                    if !order.takes() {
                        synced.skipped.push(Skipped { standard, kind, key, reason: reason(order) });
                        continue;
                    }
                    Some(current.clone())
                }
            };
            let mut taken: Vec<Entry> = log.into_iter().filter(|e| !have_log.contains(e)).cloned().collect();
            if !taken.iter().any(|e| e.hash == hash) {
                taken.push(Entry { standard, kind, key, hash, previous: previous.clone(), changed: at, author: author.clone(), front_end: front_end.clone(), removed: false });
            }
            entries.insert(path.clone(), taken);
            files.insert(path.clone(), content.clone());
            names.insert(path.clone(), (item, previous.is_some()));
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
        let mut result = Ok(());
        for (name, content) in &files {
            result = write_file(dir, name, content, &mut seen, &mut saved);
            if result.is_err() {
                break;
            }
        }
        // Only what reached the disk is a revision; an item another program changed meanwhile is skipped.
        let mut logged: Vec<Entry> = Vec::new();
        for (path, (item, replaced)) in &names {
            let Some((standard, kind, key, _)) = files.get(path).and_then(|c| rev::identify(path, c)) else { continue };
            if files.get(path).is_some_and(|content| fs::read(dir.join(path)).is_ok_and(|disk| disk == *content)) {
                logged.extend(entries.remove(path).unwrap_or_default());
                if *replaced { synced.replaced.push(item.clone()) } else { synced.added.push(item.clone()) }
            } else if result.is_ok() {
                synced.skipped.push(Skipped { standard, kind, key, reason: "changed on disk meanwhile" });
            }
        }
        self.append_history(&logged, at)?;
        result?;
        integrity::record(dir, &seen);
        remember(&self.manifest_path, seen);
        Ok(synced)
    }
}

#[cfg(test)]
mod tests;
