//! Project IDs and copies of a folder (roadmap 3.18). The ID in `Name.oecproj` names the
//! project through renames and clones, so a clone keeps it. A folder copied by hand would
//! carry it too, and two folders with one ID are taken for one project by everything that
//! goes by ID (client numbers, the server, history). Each open therefore records the
//! folder's own path in `.session/place.json` (ignored by git, so a clone has none and is
//! never taken for a copy); a copy brings the record of the original along and finds it
//! at another path while the original still holds the same project. Recognising a copy
//! changes nothing: [`renew_id`] gives it a new ID, [`keep_here`] keeps the shared ID.
//! shortcut: a copy of a folder never opened on this computer has no record and is not found, so it keeps the ID until it is opened and copied again

use super::*;

const SESSION: &str = ".session";
const PLACE: &str = "place.json";

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Place {
    path: String,
}

/// The project ID of the folder of `manifest`.
pub fn project_id(manifest: &Path) -> Result<String, String> {
    ProjectFolder::open(manifest).map(|f| f.manifest.id)
}

/// What [`recognize`] found.
#[derive(Clone, Debug, PartialEq)]
pub enum Origin {
    /// The folder is where it was last opened, or has not been opened here before.
    Here,
    /// The folder is a copy of the project folder `from`, which still holds the same project ID.
    Copy { from: PathBuf },
}

fn place_file(manifest: &Path) -> PathBuf {
    folder_of(manifest).join(SESSION).join(PLACE)
}

fn here(manifest: &Path) -> Option<PathBuf> {
    fs::canonicalize(folder_of(manifest)).ok()
}

/// Records where the folder of `manifest` is (not an error when it cannot: the folder may be read only).
fn remember_place(manifest: &Path) {
    let Some(path) = here(manifest) else { return };
    if let Ok(json) = serde_json::to_string(&Place { path: path.display().to_string() }) {
        let _ = write_atomic(&place_file(manifest), json.as_bytes());
    }
}

/// Whether the folder `dir` holds a project folder with the project ID `id`.
fn holds(dir: &Path, id: &str) -> bool {
    fs::list(dir).is_ok_and(|entries| entries.iter().any(|e| !e.stat.is_dir && is_manifest(&e.path) && ProjectFolder::open(&e.path).is_ok_and(|f| f.manifest.id == id)))
}

/// Looks at the record of the folder of `manifest` and records where it is now, unless it
/// is a copy: that stays recorded as the original's until [`renew_id`] or [`keep_here`].
pub fn recognize(manifest: &Path) -> Origin {
    let (Some(now), Ok(folder)) = (here(manifest), ProjectFolder::open(manifest)) else { return Origin::Here };
    let was = fs::read(place_file(manifest)).ok().and_then(|b| serde_json::from_slice::<Place>(&b).ok()).map(|p| PathBuf::from(p.path));
    match was {
        Some(from) if !from.as_os_str().is_empty() && from != now && holds(&from, &folder.manifest.id) => Origin::Copy { from },
        _ => {
            remember_place(manifest);
            Origin::Here
        }
    }
}

/// The copy stays the same project: its place is recorded and its ID kept.
pub fn keep_here(manifest: &Path) {
    remember_place(manifest);
}

/// Gives the folder of `manifest` a new project ID and returns it. The counters of this
/// computer (`workcopy`) go along, so the new project continues where the copy was.
pub fn renew_id(manifest: &Path) -> Result<String, String> {
    let mut folder = ProjectFolder::open(manifest)?;
    let old = folder.manifest.id.clone();
    folder.manifest.id = new_id(folder.dir(), &folder.manifest.name);
    let json = serde_json::to_string_pretty(&folder.manifest).map_err(|e| e.to_string())? + "\n";
    write_atomic(manifest, json.as_bytes())?;
    workcopy::rekey(&old, &folder.manifest.id);
    remember_place(manifest);
    Ok(folder.manifest.id)
}

impl ProjectFolder {
    /// Records the place of a folder just written (see [`recognize`]).
    pub(super) fn note_place(&self) {
        remember_place(&self.manifest_path);
    }
}

#[cfg(test)]
mod tests;
