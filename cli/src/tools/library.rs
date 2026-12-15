//! Library tools: the content hash and the revisions of the items of a project folder, and the sync of
//! items from another folder that never replaces an item by an older copy (roadmap 3.13).

use super::{param, Args, Kind, Tool};
use crate::session::Session;
use openecraft_core::store::{layout, ProjectFolderStore};
use openecraft_i18n::{tr, tr_const};
use serde_json::{json, Value};
use std::path::PathBuf;

pub static TOOLS: &[Tool] = &[
    Tool {
        name: "library_item_revisions",
        help: tr_const!("Lists the items of the project folder's library and its parts with their content hash and revisions (hash, previous hash, time, author, front end), kept in the folder's history"),
        params: &[],
        needs_project: true,
        run: revisions,
    },
    Tool {
        name: "library_sync",
        help: tr_const!("Takes the library items and parts of another project folder or master library over: new items are added, an item in place is replaced only by a newer revision of it; older copies are left and listed. The project has to be saved first"),
        params: &[param("path", Kind::Str, tr_const!("The project folder (or its .oecproj file) to take the items from"))],
        needs_project: true,
        run: sync,
    },
];

fn manifest(s: &Session) -> Result<PathBuf, String> {
    s.path.clone().filter(|p| layout::is_manifest(p)).ok_or_else(|| tr("The library items are files of a project folder: open or save the project as a folder first").to_string())
}

fn revisions(s: &mut Session, _: &Args) -> Result<Value, String> {
    let items = ProjectFolderStore::open(&manifest(s)?)?.library_revisions()?;
    Ok(json!({ "items": items }))
}

fn sync(s: &mut Session, a: &Args) -> Result<Value, String> {
    let manifest = manifest(s)?;
    if s.unsaved() {
        return Err(tr("The project has unsaved changes: save it before the library is synced").to_string());
    }
    let synced = ProjectFolderStore::open(&manifest)?.sync_library(std::path::Path::new(a.req("path")))?;
    if !synced.added.is_empty() || !synced.replaced.is_empty() {
        s.open(&manifest.to_string_lossy())?;
    }
    Ok(json!(synced))
}

#[cfg(test)]
mod tests;
