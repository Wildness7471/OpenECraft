//! Integrity of a project folder (roadmap 3.17a). A load looks at the JSON files before the
//! project is built: a file that does not parse, has the wrong shape or holds the conflict
//! markers of a merge git left half done is named with its line, and nothing is loaded.
//! Every save records the hash of each file in `.session/hashes.json` (local, ignored by git:
//! derived data is not part of the project), so the next open finds the files another program
//! changed meanwhile ([`changed_outside`]), a pull for instance, and the caller can run the
//! project data check. The first load of a day writes one archive of the folder to
//! `.session/backups/<date>.oecz`; after an app upgrade the backups older than seven days go,
//! the newest one stays.
//! shortcut: the hashes are those of the last save of any process, so a file written by a second editor is reported as changed outside too

use super::*;

const SESSION: &str = ".session";
const HASHES: &str = "hashes.json";
const BACKUPS: &str = "backups";
const STATE: &str = "backup.json";
/// Days a backup is kept after an upgrade.
pub const KEEP_DAYS: u64 = 7;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Recorded {
    files: BTreeMap<String, String>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct State {
    version: String,
}

/// The problems of the JSON files (`project.json`, `pages/`, `data/`, `library/`), one text
/// each, naming the file and for conflict markers the line.
pub fn damaged<'a>(files: impl IntoIterator<Item = (&'a String, &'a Vec<u8>)>) -> Vec<String> {
    let mut found = Vec::new();
    for (name, content) in files {
        // The index is read under the name of the split format.
        let name = if name == storage::INDEX { INDEX_FILE } else { name.as_str() };
        if !name.ends_with(".json") {
            continue;
        }
        let Ok(text) = std::str::from_utf8(content) else {
            found.push(tr_fmt!("{}: not valid text (UTF-8)", name));
            continue;
        };
        if let Some(line) = storage::inspect::conflict_line(text) {
            found.push(tr_fmt!("{}, line {}: a merge was left unfinished (conflict marker)", name, line));
        } else {
            match serde_json::from_str::<serde_json::Value>(text) {
                Err(e) => found.push(tr_fmt!("{}: not valid JSON ({})", name, e)),
                Ok(v) if !v.is_object() && (name == INDEX_FILE || name.starts_with("pages/")) => found.push(tr_fmt!("{}: expected a JSON object", name)),
                Ok(_) => {}
            }
        }
    }
    found
}

/// The refusal text of a damaged folder.
pub fn refusal(problems: &[String]) -> String {
    tr_fmt!("The project files are damaged and were not loaded:\n{}", problems.join("\n"))
}

fn session(dir: &Path) -> PathBuf {
    dir.join(SESSION)
}

/// Records the hashes of the files as written or read.
pub(super) fn record(dir: &Path, seen: &Seen) {
    let files = seen.iter().filter(|(_, h)| !h.is_empty()).map(|(p, h)| (p.clone(), h.clone())).collect();
    if let Ok(json) = serde_json::to_string(&Recorded { files }) {
        let _ = write_atomic(&session(dir).join(HASHES), json.as_bytes());
    }
}

/// The files that differ from the last save, or that were added or removed since (empty
/// when no save was recorded here).
pub fn changed_outside(manifest: &Path) -> Vec<String> {
    let dir = folder_of(manifest);
    let Some(old) = fs::read(session(dir).join(HASHES)).ok().and_then(|b| serde_json::from_slice::<Recorded>(&b).ok()) else { return Vec::new() };
    let now: BTreeMap<String, String> = hash_disk(dir).into_iter().filter(|(_, h)| !h.is_empty()).collect();
    let mut changed: BTreeSet<String> = now.iter().filter(|(p, h)| old.files.get(*p) != Some(h)).map(|(p, _)| p.clone()).collect();
    changed.extend(old.files.keys().filter(|p| !now.contains_key(*p)).cloned());
    changed.into_iter().collect()
}

/// The backups of the folder, oldest first.
pub fn backups(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::list(session(dir).join(BACKUPS)).into_iter().flatten().map(|e| e.path).filter(|p| p.extension().is_some_and(|e| e == "oecz")).collect();
    found.sort();
    found
}

/// Writes the daily backup of `prj` unless one exists for the day of `now` (seconds since
/// 1970); after an upgrade (the version of the last run differs) prunes the older ones.
/// Returns the file written.
pub(super) fn daily(folder: &ProjectFolder, prj: &Project, now: u64, version: &str) -> Result<Option<PathBuf>, String> {
    let dir = folder.dir();
    let today = openecraft_parts::date_from_unix(now);
    let file = session(dir).join(BACKUPS).join(format!("{today}.oecz"));
    let written = if fs::exists(&file) {
        None
    } else {
        let bytes = folder.archive_with(prj, &ArchiveOptions { date: today.clone(), ..Default::default() }, Vec::new())?;
        write_atomic(&file, &bytes)?;
        Some(file)
    };
    let state = session(dir).join(STATE);
    let upgraded = fs::read(&state).ok().and_then(|b| serde_json::from_slice::<State>(&b).ok()).is_none_or(|s| s.version != version);
    if upgraded {
        prune(dir, now);
        if let Ok(json) = serde_json::to_string(&State { version: version.into() }) {
            write_atomic(&state, json.as_bytes())?;
        }
    }
    Ok(written)
}

/// Removes the backups older than [`KEEP_DAYS`] days; the newest stays.
pub fn prune(dir: &Path, now: u64) {
    let cutoff = openecraft_parts::date_from_unix(now.saturating_sub(KEEP_DAYS * 86_400));
    let all = backups(dir);
    let newest = all.last().cloned();
    for path in all {
        let old = path.file_stem().is_some_and(|s| s.to_string_lossy().as_ref() < cutoff.as_str());
        if old && Some(&path) != newest.as_ref() {
            let _ = fs::remove_file(&path);
        }
    }
}

#[cfg(test)]
mod tests;
