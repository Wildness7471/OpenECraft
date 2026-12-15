//! Client numbers of working copies (ADR 0001, roadmap item 3.28).
//!
//! Copies of a project folder under version control are edited apart and merged later,
//! and there is no server to hand out client numbers. Each computer therefore picks a
//! random unused client number for the project and records it in
//! `data/clients/<n>.json` of the folder, mapped to its random computer ID kept in the
//! settings folder (outside the project), so a reclone reuses the number. Client 0 is
//! registered like any other: the first copy of a project, or one from before client
//! numbers, takes it.
//!
//! The counter of every client counts up from 0 and is continued from a record in the
//! settings folder, keyed by project, that also keeps the open block of each kind
//! ([`WorkCopy::block_id`]): no id is reused after a branch switch, and a new session
//! does not start new group files. Two copies that took the same number before either
//! pushed are found when a pull or merge brings in a client file with another computer
//! ID ([`Opened::Clash`]); the local copy takes a new number and renumbers its unpushed
//! objects ([`WorkCopy::renumber_unpushed`]).
//!
//! `data/next_id.json` of older folders is read once (the counter of client 0) and never
//! written again.

use crate::storage::fs;
use crate::model::Project;
use crate::objectid::{client_of, lowest_unused, make};
use openecraft_i18n::{io_error, tr, tr_fmt};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The folder of the client files, relative to the project folder.
pub const CLIENTS: &str = "data/clients";

/// The start of the counter of an older folder's client 0 is picked from this many
/// slots of this size above its counter.
pub const ID_SLOT: u64 = 1024;
const ID_SLOTS: u64 = 1 << 16;

static SETTINGS: OnceLock<PathBuf> = OnceLock::new();

/// Names the settings folder of this program (where the computer ID and the records
/// are kept). Without it ([`settings_dir`] is none) a working copy takes a random
/// client number for the session and registers nothing, as in the browser.
pub fn set_settings_dir(dir: PathBuf) {
    let _ = SETTINGS.set(dir);
}

pub fn settings_dir() -> Option<&'static Path> {
    SETTINGS.get().map(PathBuf::as_path)
}

/// A random number (the seed of the hash maps of this process, which differs from
/// map to map).
pub(crate) fn random() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new().build_hasher().finish()
}

/// Content of `data/clients/<n>.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct ClientFile {
    computer: String,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Computer {
    id: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Manifest {
    id: String,
}

/// The open block of a kind: counters `first..first + size`, `used` of them taken.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Block {
    pub first: u64,
    pub size: u64,
    pub used: u64,
}

/// What a computer keeps for a project outside git, beside its computer ID.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    pub client: u16,
    /// The counter the next object of the client gets.
    pub next: u64,
    pub blocks: BTreeMap<String, Block>,
}

/// How [`WorkCopy::open`] found the folder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Opened {
    /// The number of this computer, registered in the folder.
    Known,
    /// A number taken now and registered in the folder.
    Registered,
    /// The number this computer used (`from`) is registered for another computer, a
    /// pull or merge brought it in: a new number was taken.
    Clash { from: u16 },
}

/// The client of a working copy of one project folder.
#[derive(Debug)]
pub struct WorkCopy {
    record_path: PathBuf,
    pub client: u16,
    pub record: Record,
}

fn cannot_write(path: &Path, e: &std::io::Error) -> String {
    tr_fmt!("Cannot write {}: {}", path.display(), io_error(e))
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| cannot_write(dir, &e))?;
    }
    let text = serde_json::to_string(value).map_err(|e| e.to_string())? + "\n";
    fs::write(path, text).map_err(|e| cannot_write(path, &e))
}

fn read_json<T: Default + for<'a> Deserialize<'a>>(path: &Path) -> T {
    fs::read(path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
}

/// The random ID of this computer, made when the settings folder holds none.
fn computer_id(settings: &Path) -> Result<String, String> {
    let path = settings.join("computer.json");
    let known: Computer = read_json(&path);
    if !known.id.is_empty() {
        return Ok(known.id);
    }
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let id = crate::storage::sha256(format!("{:x}{:x}{nanos}{}", random(), random(), std::process::id()).as_bytes())[..32].to_string();
    write_json(&path, &Computer { id: id.clone() })?;
    Ok(id)
}

/// The client numbers of a folder with the computer each is registered for.
pub fn table(folder: &Path) -> BTreeMap<u16, String> {
    let Ok(entries) = fs::list(folder.join(CLIENTS)) else { return BTreeMap::new() };
    entries
        .into_iter()
        .filter_map(|e| {
            let path = e.path;
            let number = path.file_stem()?.to_str()?.parse().ok().filter(|_| path.extension().is_some_and(|x| x == "json"))?;
            Some((number, read_json::<ClientFile>(&path).computer))
        })
        .collect()
}

fn register(folder: &Path, number: u16, computer: &str) -> Result<(), String> {
    write_json(&folder.join(CLIENTS).join(format!("{number}.json")), &ClientFile { computer: computer.into() })
}

/// A random number not in `used`, from 1 up (0 is for the first copy of a project).
fn pick(used: &BTreeMap<u16, String>, pick: &mut dyn FnMut() -> u16) -> Result<u16, String> {
    for _ in 0..64 {
        let n = pick();
        if n != 0 && !used.contains_key(&n) {
            return Ok(n);
        }
    }
    lowest_unused(used.keys().copied()).ok_or_else(|| tr("The client table is full").to_string())
}

/// A project key safe as a file name.
fn key_of(project: &str) -> String {
    project.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect()
}

/// Carries the record of project `old` over to project `new` (a folder given a new project ID).
pub fn rekey(old: &str, new: &str) {
    let Some(settings) = settings_dir() else { return };
    let dir = settings.join("clients");
    if let Ok(bytes) = fs::read(dir.join(format!("{}.json", key_of(old)))) {
        let _ = fs::write(dir.join(format!("{}.json", key_of(new))), bytes);
    }
}

impl WorkCopy {
    /// The client of this computer in `folder`, a project folder with the project ID
    /// `project`; `settings` is the settings folder of the computer.
    pub fn open(folder: &Path, settings: &Path, project: &str) -> Result<(WorkCopy, Opened), String> {
        WorkCopy::open_with(folder, settings, project, &mut || (random() % (u64::from(u16::MAX) + 1)) as u16)
    }

    /// [`WorkCopy::open`] with the source of the random numbers (for tests).
    pub fn open_with(folder: &Path, settings: &Path, project: &str, random: &mut dyn FnMut() -> u16) -> Result<(WorkCopy, Opened), String> {
        let computer = computer_id(settings)?;
        let record_path = settings.join("clients").join(format!("{}.json", key_of(project)));
        let kept = fs::is_file(&record_path).then(|| read_json::<Record>(&record_path));
        let mut table = table(folder);
        let mine: Vec<u16> = table.iter().filter(|(_, c)| **c == computer).map(|(n, _)| *n).collect();
        let (client, opened) = match (&kept, mine.first()) {
            (Some(r), Some(_)) if mine.contains(&r.client) => (r.client, Opened::Known),
            // A reclone, or a folder with several numbers of this computer: the lowest.
            (_, Some(n)) => (*n, Opened::Known),
            // Registered for another computer: a pull or merge brought that in.
            (Some(r), None) if table.contains_key(&r.client) => {
                let n = pick(&table, random)?;
                register(folder, n, &computer)?;
                (n, Opened::Clash { from: r.client })
            }
            // The folder has no file of this computer (another branch): the same number again.
            (Some(r), None) => {
                register(folder, r.client, &computer)?;
                (r.client, Opened::Registered)
            }
            // The first copy takes 0, a project of an earlier version too.
            (None, None) => {
                let n = if table.is_empty() { 0 } else { pick(&table, random)? };
                register(folder, n, &computer)?;
                (n, Opened::Registered)
            }
        };
        table.insert(client, computer);
        // Counters count up from 0 for a number of its own.
        let record = kept.filter(|r| r.client == client).unwrap_or(Record { client, ..Default::default() });
        Ok((WorkCopy { record_path, client, record }, opened))
    }

    /// Makes `prj` create its objects as this client, counting on from the record and from
    /// the ids in use (never below what the record kept: no id is reused after a branch
    /// switch). The counter of an older project folder (`data/next_id.json`) is the
    /// counter of client 0.
    pub fn apply(&self, prj: &mut Project) {
        let legacy = prj.next_id;
        prj.claim.client = self.client;
        prj.next_id = self.record.next.max(if self.client == 0 { legacy } else { 0 });
        prj.fix_next_id();
    }

    /// Keeps the counter of `prj` (and the open blocks) in the record outside git.
    pub fn save(&mut self, prj: &Project) -> Result<(), String> {
        if prj.claim.client == self.client {
            self.record.next = self.record.next.max(prj.next_id);
        }
        write_json(&self.record_path, &self.record)
    }

    /// The next id of `kind`, one of an aligned block of `size` counters reserved for it:
    /// the records of a kind made together sit together, and a block of an earlier
    /// session is continued ([`Record::blocks`]) until it is full.
    pub fn block_id(&mut self, prj: &mut Project, kind: &str, size: u64) -> u64 {
        let size = size.max(1);
        let open = self.record.blocks.get(kind).copied().filter(|b| b.size == size && b.used < b.size);
        let block = open.unwrap_or_else(|| {
            let first = prj.next_id.max(self.record.next).div_ceil(size) * size;
            Block { first, size, used: 0 }
        });
        prj.next_id = prj.next_id.max(block.first + block.size);
        self.record.next = self.record.next.max(prj.next_id);
        self.record.blocks.insert(kind.into(), Block { used: block.used + 1, ..block });
        make(self.client, block.first + block.used)
    }

    /// After a clash: gives the objects of this copy that the other copies have not seen
    /// (ids of the old client that `base`, the project as last pushed, lacks) ids of the
    /// new client, in `mine`, and every reference to them.
    pub fn renumber_unpushed(&mut self, mine: &mut Project, base: &Project, from: u16) -> Result<usize, String> {
        mine.sync_device_ids();
        let old: BTreeSet<u64> = base.object_ids().into_iter().collect();
        let unpushed: BTreeSet<u64> = mine.object_ids().into_iter().filter(|id| client_of(*id) == from && !old.contains(id)).collect();
        let map: BTreeMap<u64, u64> = unpushed.iter().enumerate().map(|(i, id)| (*id, make(self.client, i as u64))).collect();
        if !map.is_empty() {
            let mut json: Value = serde_json::from_str(&mine.to_json()).map_err(|e| e.to_string())?;
            remap(&mut json, "", &map, from == 0, false);
            let mut out = Project::from_json(&json.to_string())?;
            out.claim = mine.claim.clone();
            *mine = out;
        }
        self.record = Record { client: self.client, ..Default::default() };
        self.apply(mine);
        Ok(map.len())
    }
}

/// A key that holds an id or ids (client 0: ids are small numbers, which are told from
/// other numbers by their key; the ids of other clients by their value).
fn id_key(key: &str) -> bool {
    key == "id" || key == "ids" || key.ends_with("_id") || key.ends_with("_ids") || key == "mounted_on"
}

/// `ids`: below a key that holds ids (a map of names to ids, `device_ids`), where every
/// number and every numeric key is one.
fn remap(v: &mut Value, key: &str, map: &BTreeMap<u64, u64>, by_key: bool, ids: bool) {
    let ids = !by_key || ids || id_key(key);
    match v {
        Value::Number(n) => {
            if let Some(new) = n.as_u64().filter(|_| ids).and_then(|id| map.get(&id)) {
                *n = (*new).into();
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|x| remap(x, key, map, by_key, ids && by_key)),
        Value::Object(fields) => {
            let old = std::mem::take(fields);
            for (k, mut x) in old {
                remap(&mut x, &k, map, by_key, ids && by_key);
                let renamed = k.parse::<u64>().ok().filter(|_| ids).and_then(|id| map.get(&id)).map_or(k, |new| new.to_string());
                fields.insert(renamed, x);
            }
        }
        _ => {}
    }
}

impl Project {
    /// Takes the client number of this working copy of a project folder (`manifest`, its
    /// `.oecproj` file), replacing the random jump of the counter on every open. Done
    /// once per folder: later calls only keep the counter in the record outside git. A
    /// project without a folder, or a program without a settings folder (the browser),
    /// takes a random number for the session; a subproject keeps to its reserved ids.
    pub fn claim_client(&mut self, manifest: Option<&Path>) -> Option<Opened> {
        if self.subprojects.parent.is_some() {
            return None;
        }
        let place = manifest.and_then(Path::parent).map(Path::to_path_buf);
        let done = self.claim.place.is_some() && place.as_ref().is_none_or(|p| self.claim.place.as_ref() == Some(p));
        if let (Some(manifest), Some(place), Some(settings)) = (manifest, place.as_ref(), settings_dir()) {
            // The ID of the project, from its manifest (`Name.oecproj`).
            let project = read_json::<Manifest>(manifest).id;
            if let Ok((mut copy, opened)) = WorkCopy::open(place, settings, &project) {
                if !done || copy.client != self.claim.client {
                    // shortcut: until a clash is resolved before the merge (3.29/3.31), an older folder's client 0 starts at a random slot above its counter, as `scatter_ids` did, so clones do not hand out the same ids.
                    if opened == Opened::Registered && copy.client == 0 && copy.record.next == 0 && self.next_id > 1 {
                        copy.record.next = self.next_id + (random() % ID_SLOTS + 1) * ID_SLOT;
                    }
                    copy.apply(self);
                    self.claim.place = Some(place.clone());
                }
                let _ = copy.save(self);
                return Some(opened);
            }
        }
        if self.claim.place.is_none() {
            let used: BTreeSet<u16> = self.object_ids().into_iter().map(client_of).collect();
            let number = (0..64).map(|_| (random() % u64::from(u16::MAX) + 1) as u16).find(|n| !used.contains(n)).unwrap_or(1);
            self.use_client(number);
            self.claim.place = Some(PathBuf::new());
        }
        None
    }
}

#[cfg(test)]
mod tests;
