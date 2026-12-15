//! The open cache (roadmap 3.27): `.cache/open.bin` in the project folder, a binary image of the
//! project as [`ProjectFolder::load`] built it, so that the next open parses nothing and reads no
//! file. It is derived data (git ignores `.cache/`, archives and backups leave it out, the integrity
//! check does not look at it) and never an error: a missing, truncated, damaged or older cache is
//! ignored and written again.
//!
//! The file is a header (magic, version), named sections (`stamps`, `project`, `pages`; another
//! cache, such as the results cache of 2.11, adds sections and bumps the version) and a BLAKE3
//! hash of all before it. The project without its pages is one deflated JSON text, every page is
//! one deflated JSON text of its own so that open and write run on all threads.
//!
//! The image is valid when the folder lists the same files as when it was written and each one
//! matches its stamp: size and change time equal, or, when either differs, the content hash equal.
//! A file whose change time lies within [`RESOLUTION`] of the time the cache's listing began is
//! hashed even when size and time match: an edit right after the listing can leave both as they
//! were (racily clean, as in git).
//! shortcut: the image is of the open only, a save does not write it (the next open does), and no open-time index is in it yet

use super::*;
use crate::model::{Drawn, FORMAT};
use crate::parallel::par_map;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CACHE: &str = ".cache/open.bin";
const MAGIC: &[u8; 8] = b"OECCACHE";
/// Raised with every change of the sections or of the model the image holds. The version of the
/// program is part of the stamps too, so another build never reads an image of this one.
const VERSION: u32 = 2;
/// The coarsest change time of the file systems in use (FAT: two seconds).
const RESOLUTION: Duration = Duration::from_secs(2);
const HASH: usize = 32;

type Time = (u64, u32);

fn format() -> (u32, u32) {
    (FORMAT, FOLDER_LAYOUT)
}

fn time(t: SystemTime) -> Time {
    t.duration_since(UNIX_EPOCH).map_or((0, 0), |d| (d.as_secs(), d.subsec_nanos()))
}

/// What the cache knows of the files: the stamps of the rows and library files with their
/// hashes, the embedded files the project names, and when the folder was listed.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Stamps {
    build: String,
    /// `model::FORMAT` and `FOLDER_LAYOUT` of the image: a build that changes one without a new version reads no image.
    format: (u32, u32),
    listed: Time,
    /// Path, size, change time (none: unknown), hash.
    files: Vec<(String, u64, Option<Time>, String)>,
    /// `documents/<name>`, size and change time.
    documents: Vec<(String, u64, Option<Time>)>,
}

/// The files of the rows and the library as the folder lists them now (`None`: no folder to list).
pub(super) struct Listing {
    /// Taken before the files were listed.
    began: SystemTime,
    files: BTreeMap<String, (u64, Option<SystemTime>)>,
}

/// Lists the files `load` reads (all but the embedded files) with size and change time.
pub(super) fn listing(dir: &Path) -> Option<Listing> {
    let began = SystemTime::now();
    let mut files = BTreeMap::new();
    let index = fs::stat(dir.join(INDEX_FILE)).ok()?;
    files.insert(INDEX_FILE.to_string(), (index.size, index.modified));
    let mut todo: Vec<PathBuf> = ["pages", "data", LIBRARY].iter().map(|top| dir.join(top)).collect();
    while let Some(folder) = todo.pop() {
        let Ok(entries) = fs::list(&folder) else { continue };
        for entry in entries {
            if entry.stat.is_dir {
                todo.push(entry.path);
                continue;
            }
            let rel = rel_path(dir, &entry.path);
            let read = if rel.starts_with(LIBRARY) { library::is_file(&rel) } else { !rel.starts_with(workcopy::CLIENTS) };
            if read && entry.path.extension().is_none_or(|e| e != "tmp") {
                files.insert(rel, (entry.stat.size, entry.stat.modified));
            }
        }
    }
    Some(Listing { began, files })
}

/// The project and the hashes of its files from a valid cache.
pub(super) fn read(dir: &Path, listing: &Listing, lazy: bool) -> Option<(Loaded, Seen)> {
    let bytes = fs::read(dir.join(CACHE)).ok()?;
    let sections = sections(&bytes)?;
    let stamps: Stamps = serde_json::from_slice(sections.get("stamps")?).ok()?;
    if stamps.build != env!("CARGO_PKG_VERSION") || stamps.format != format() {
        return None;
    }
    let hashed = valid(dir, &stamps, listing)?;
    let skeleton = inflate(sections.get("project")?)?;
    let mut project = Project::read_json(std::str::from_utf8(&skeleton).ok()?).ok()?;
    let chunks = chunks(sections.get("pages")?)?;
    project.pages = par_map(&chunks, |chunk| inflate(chunk).and_then(|json| serde_json::from_slice::<Page>(&json).ok())).into_iter().collect::<Option<_>>()?;
    // The drawn content of each page (no bytes: none). A lazy open leaves it in the graphics file the listing has.
    let drawn = self::chunks(sections.get("drawn")?)?;
    if drawn.len() != project.pages.len() {
        return None;
    }
    let mut parse = Vec::new();
    for (page, chunk) in project.pages.iter_mut().zip(&drawn) {
        if chunk.is_empty() {
            continue;
        }
        if lazy && listing.files.contains_key(&storage::graphics_path(page.id)) {
            page.mark_unloaded();
        } else {
            parse.push((page, *chunk));
        }
    }
    let parsed = par_map(&parse, |(_, chunk)| inflate(chunk).and_then(|json| serde_json::from_slice::<Drawn>(&json).ok()));
    for ((page, _), drawn) in parse.into_iter().zip(parsed) {
        page.put_drawn(drawn?);
    }
    // The ids that `serde` skips, as `Project::from_json` binds them.
    project.bind_devices();
    if hashed {
        // The files that were hashed were found the same: stamp them as they are now, so that the next open need not hash them (best effort).
        let files = stamps.files.iter().map(|(name, _, _, hash)| (name.clone(), listing.files[name].0, listing.files[name].1.map(time), hash.clone())).collect();
        let renewed = Stamps { build: stamps.build.clone(), format: stamps.format, listed: time(listing.began), files, documents: stamps.documents.clone() };
        let mut again: Vec<(&str, Vec<u8>)> = sections.iter().filter(|(name, _)| **name != "stamps").map(|(name, bytes)| (*name, bytes.to_vec())).collect();
        again.push(("stamps", serde_json::to_vec(&renewed).ok()?));
        let _ = write_atomic(&dir.join(CACHE), &image(&again));
    }
    let mut seen: Seen = stamps.files.into_iter().map(|(name, _, _, hash)| (name, hash)).collect();
    seen.extend(stamps.documents.into_iter().map(|(name, ..)| (name, String::new())));
    Some((Loaded { project, conversion: Conversion { from: FORMAT, steps: Vec::new() } }, seen))
}

/// Whether the files are those of the stamps: the same names, and each one the same by size and
/// change time or by hash; then whether some were only found the same by hash.
fn valid(dir: &Path, stamps: &Stamps, listing: &Listing) -> Option<bool> {
    let known = stamps.files.len() == listing.files.len() && stamps.files.iter().all(|(name, ..)| listing.files.contains_key(name));
    let documents = stamps.documents.iter().all(|(name, len, modified)| fs::stat(dir.join(name)).is_ok_and(|s| !s.is_dir && s.size == *len && modified.is_some() && s.modified.map(time) == *modified));
    // A size that differs never matches by hash: no file is read for a folder that changed much.
    if !known || !documents || stamps.files.iter().any(|(name, len, ..)| listing.files[name].0 != *len) {
        return None;
    }
    let racy = time(stamps_listed(stamps).checked_sub(RESOLUTION).unwrap_or(UNIX_EPOCH));
    let doubtful: Vec<&(String, u64, Option<Time>, String)> = stamps
        .files
        .iter()
        .filter(|(name, len, modified, _)| {
            let (now_len, now_time) = listing.files[name];
            !(now_len == *len && modified.is_some() && now_time.map(time) == *modified && modified.is_some_and(|m| m < racy))
        })
        .collect();
    let same = par_map(&doubtful, |(name, _, _, hash)| fs::read(dir.join(name)).is_ok_and(|content| storage::hash(&content) == *hash)).into_iter().all(|same| same);
    same.then_some(!doubtful.is_empty())
}

fn stamps_listed(stamps: &Stamps) -> SystemTime {
    UNIX_EPOCH + Duration::new(stamps.listed.0, stamps.listed.1)
}

/// Writes the cache for the project as `load` built it from the files `seen` (listed before they
/// were read). Best effort: a folder that cannot be written has no cache.
pub(super) fn write(dir: &Path, loaded: Loaded, seen: &Seen, listing: &Listing) -> Loaded {
    if loaded.conversion.converted() || loaded.conversion.newer() {
        return loaded;
    }
    let Loaded { project, conversion } = loaded;
    let project = try_write(dir, project, seen, listing);
    Loaded { project, conversion }
}

/// The project is handed back, as the pages are taken out of it while the image is made.
fn try_write(dir: &Path, project: Project, seen: &Seen, listing: &Listing) -> Project {
    let mut project = project;
    let pages = std::mem::take(&mut project.pages);
    let skeleton = serde_json::to_vec(&project).ok().map(|json| deflate(&json));
    project.pages = pages;
    // The drawn content is a section of its own, so that a lazy open parses none of it.
    let drawn: Vec<Drawn> = project.pages.iter_mut().map(Page::take_drawn).collect();
    let _ = image_of(dir, &project, &drawn, skeleton, seen, listing);
    for (page, drawn) in project.pages.iter_mut().zip(drawn) {
        page.put_drawn(drawn);
    }
    project
}

fn image_of(dir: &Path, project: &Project, drawn: &[Drawn], skeleton: Option<Vec<u8>>, seen: &Seen, listing: &Listing) -> Option<()> {
    let files = seen.iter().filter(|(name, _)| listing.files.contains_key(*name)).map(|(name, hash)| {
        let (len, modified) = listing.files[name];
        (name.clone(), len, modified.map(time), hash.clone())
    });
    let documents = seen.keys().filter(|name| name.starts_with("documents/")).filter_map(|name| {
        let stat = fs::stat(dir.join(name)).ok()?;
        Some((name.clone(), stat.size, stat.modified.map(time)))
    });
    let stamps = Stamps { build: env!("CARGO_PKG_VERSION").into(), format: format(), listed: time(listing.began), files: files.collect(), documents: documents.collect() };
    // Every file the listing saw was read, or the folder changed while it was read: no image then.
    if stamps.files.len() != listing.files.len() {
        return None;
    }
    let pages = pack(par_map(&project.pages, |page| serde_json::to_vec(page).ok().map(|json| deflate(&json))))?;
    let drawn = pack(par_map(drawn, |drawn| if drawn.is_empty() { Some(Vec::new()) } else { serde_json::to_vec(drawn).ok().map(|json| deflate(&json)) }))?;
    let image = image(&[("stamps", serde_json::to_vec(&stamps).ok()?), ("project", skeleton?), ("pages", pages), ("drawn", drawn)]);
    write_atomic(&dir.join(CACHE), &image).ok()
}

/// The chunks as a section: a count, then length and bytes of each.
fn pack(chunks: Vec<Option<Vec<u8>>>) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    out.extend((chunks.len() as u32).to_le_bytes());
    for chunk in chunks {
        let chunk = chunk?;
        out.extend((chunk.len() as u32).to_le_bytes());
        out.extend(chunk);
    }
    Some(out)
}

fn deflate(bytes: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec(bytes, 1)
}

fn inflate(bytes: &[u8]) -> Option<Vec<u8>> {
    miniz_oxide::inflate::decompress_to_vec_with_limit(bytes, crate::zip::MAX_UNPACKED).ok()
}

/// Magic, version, the sections (name, length, bytes) and the BLAKE3 hash of all of it.
fn image(sections: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    out.extend(VERSION.to_le_bytes());
    out.extend((sections.len() as u32).to_le_bytes());
    for (name, bytes) in sections {
        out.push(name.len() as u8);
        out.extend(name.as_bytes());
        out.extend((bytes.len() as u64).to_le_bytes());
        out.extend(bytes);
    }
    let hash = blake3::hash(&out);
    out.extend(hash.as_bytes());
    out
}

/// The sections of an image; none for one that is truncated, damaged or of another version.
fn sections(bytes: &[u8]) -> Option<BTreeMap<&str, &[u8]>> {
    let (body, hash) = bytes.split_at(bytes.len().checked_sub(HASH)?);
    if blake3::hash(body).as_bytes() != hash {
        return None;
    }
    let mut rest = body.strip_prefix(MAGIC.as_slice())?;
    let version = take(&mut rest, 4)?;
    if u32::from_le_bytes(version.try_into().ok()?) != VERSION {
        return None;
    }
    let count = u32::from_le_bytes(take(&mut rest, 4)?.try_into().ok()?);
    let mut found = BTreeMap::new();
    for _ in 0..count {
        let name = take(&mut rest, 1)?[0] as usize;
        let name = std::str::from_utf8(take(&mut rest, name)?).ok()?;
        let len = u64::from_le_bytes(take(&mut rest, 8)?.try_into().ok()?);
        found.insert(name, take(&mut rest, usize::try_from(len).ok()?)?);
    }
    rest.is_empty().then_some(found)
}

/// The chunks of the `pages` or `drawn` section: a count, then length and bytes of each.
fn chunks(mut rest: &[u8]) -> Option<Vec<&[u8]>> {
    let count = u32::from_le_bytes(take(&mut rest, 4)?.try_into().ok()?);
    let mut found = Vec::new();
    for _ in 0..count {
        let len = u32::from_le_bytes(take(&mut rest, 4)?.try_into().ok()?);
        found.push(take(&mut rest, len as usize)?);
    }
    rest.is_empty().then_some(found)
}

fn take<'a>(rest: &mut &'a [u8], len: usize) -> Option<&'a [u8]> {
    (rest.len() >= len).then(|| {
        let (head, tail) = rest.split_at(len);
        *rest = tail;
        head
    })
}

#[cfg(test)]
mod tests;
