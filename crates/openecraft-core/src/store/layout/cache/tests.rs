use super::*;
use crate::document::Document;
use crate::model::PageKind;
use crate::sample::demo_project;
use std::fs::File;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openecraft-cache-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn with_document() -> Project {
    let mut prj = demo_project();
    let id = prj.new_id();
    let mut doc = Page::new(id, "8", "Data sheet", PageKind::Document);
    doc.document = Some(Document::new("sheet.pdf", b"%PDF-1.4 test"));
    prj.pages.push(doc);
    prj
}

/// A saved project folder whose files are a minute old (older than the racy window), and its manifest.
fn aged_folder(name: &str) -> (PathBuf, PathBuf, Project) {
    let dir = temp_dir(name);
    let prj = with_document();
    let manifest = dir.join("plant.oecproj");
    ProjectFolder::create_at(&manifest, &prj).unwrap();
    let old = SystemTime::now() - Duration::from_secs(3600);
    for path in walk(&dir).into_iter().filter(|p| !p.starts_with(dir.join(".cache")) && !p.starts_with(dir.join(".session"))) {
        set_time(&path, old);
    }
    (dir, manifest, prj)
}

fn set_time(path: &Path, time: SystemTime) {
    File::options().write(true).open(path).unwrap().set_modified(time).unwrap();
}

fn modified(path: &Path) -> SystemTime {
    std::fs::metadata(path).unwrap().modified().unwrap()
}

fn load(manifest: &Path) -> Loaded {
    ProjectFolder::open(manifest).unwrap().load().unwrap()
}

fn cached(dir: &Path) -> bool {
    listing(dir).and_then(|listing| read(dir, &listing, false)).is_some()
}

/// A page file of the folder and its content.
fn a_page(dir: &Path) -> (PathBuf, String) {
    let path = walk(&dir.join("pages")).into_iter().find(|p| p.extension().is_some_and(|e| e == "json")).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    (path, text)
}

/// The text of the page file with one letter of its name changed: the same size.
fn same_size(text: &str) -> String {
    let key = "\"name\": \"";
    let at = text.find(key).unwrap() + key.len();
    let mut bytes = text.as_bytes().to_vec();
    bytes[at] = if bytes[at] == b'X' { b'Y' } else { b'X' };
    String::from_utf8(bytes).unwrap()
}

#[test]
fn the_first_open_writes_the_cache_and_the_next_reads_it() {
    let (dir, manifest, prj) = aged_folder("hit");
    assert!(!cached(&dir));
    let first = load(&manifest);
    assert!(dir.join(".cache/open.bin").is_file());
    assert!(cached(&dir));
    let (again, seen) = read(&dir, &listing(&dir).unwrap(), false).unwrap();
    assert!(again.project == first.project, "the image is the project of the files");
    assert_eq!(again.project.to_json(), first.project.to_json());
    assert_eq!(again.conversion, first.conversion);
    assert!(seen.contains_key("project.json") && seen.keys().any(|k| k.starts_with("documents/")), "{:?}", seen.keys().take(5).collect::<Vec<_>>());
    assert_eq!(load(&manifest).project, first.project);
    assert_eq!(first.project.pages.len(), prj.pages.len());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_hit_reads_no_file_and_a_save_still_finds_what_others_changed() {
    let (dir, manifest, _) = aged_folder("trust");
    let first = load(&manifest);
    // An edit that leaves size and time as they were, an hour old: trusted, as git trusts its index.
    let (path, text) = a_page(&dir);
    let old = modified(&path);
    std::fs::write(&path, same_size(&text)).unwrap();
    set_time(&path, old);
    assert!(load(&manifest).project == first.project, "served from the image");
    // The hashes of the image are those the save compares with: the changed file is foreign, not overwritten.
    let saved = ProjectFolder::open(&manifest).unwrap().save(&first.project).unwrap();
    assert_eq!(saved.foreign, 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_changed_by_git_invalidates_the_cache() {
    let (dir, manifest, _) = aged_folder("git");
    let first = load(&manifest);
    let (path, text) = a_page(&dir);
    // A different size and a new time, as a checkout leaves a file.
    std::fs::write(&path, text.replacen("\"name\": \"", "\"name\": \"Changed ", 1)).unwrap();
    assert!(!cached(&dir));
    let second = load(&manifest);
    assert!(second.project != first.project || !text.contains("\"name\": \""));
    assert_eq!(load(&manifest).project, second.project);
    assert!(cached(&dir), "written again");
    // A file added or removed changes the listing.
    std::fs::write(dir.join("pages/extra.json"), "{}").unwrap();
    assert!(!cached(&dir));
    std::fs::remove_file(dir.join("pages/extra.json")).unwrap();
    assert!(cached(&dir));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_new_time_with_the_same_content_keeps_the_cache() {
    let (dir, manifest, _) = aged_folder("touch");
    load(&manifest);
    let (path, _) = a_page(&dir);
    let touched = SystemTime::now() - Duration::from_secs(60);
    set_time(&path, touched);
    assert!(cached(&dir), "the hash is the same");
    // The stamps were renewed by that read: an edit that keeps size and this time is trusted, not hashed.
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, same_size(&text)).unwrap();
    set_time(&path, touched);
    assert!(cached(&dir), "no hashing of a file whose stamp matches");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_same_size_edit_right_after_the_cache_was_written_is_found() {
    let dir = temp_dir("racy");
    let prj = with_document();
    let manifest = dir.join("plant.oecproj");
    ProjectFolder::create_at(&manifest, &prj).unwrap();
    // The files are as new as the cache: their change time is within the resolution of its listing.
    let future = SystemTime::now() + Duration::from_secs(3600);
    for path in walk(&dir).into_iter().filter(|p| !p.starts_with(dir.join(".session"))) {
        set_time(&path, future);
    }
    let first = load(&manifest);
    let (path, text) = a_page(&dir);
    let stamp = modified(&path);
    std::fs::write(&path, same_size(&text)).unwrap();
    set_time(&path, stamp);
    assert_eq!(std::fs::metadata(&path).unwrap().len(), text.len() as u64);
    assert_eq!(modified(&path), stamp, "size and time as the cache has them");
    assert!(!cached(&dir), "hashed although size and time match");
    let second = load(&manifest);
    assert!(second.project != first.project);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_damaged_cache_is_ignored_and_written_again() {
    let (dir, manifest, _) = aged_folder("damaged");
    let first = load(&manifest);
    let file = dir.join(".cache/open.bin");
    let good = std::fs::read(&file).unwrap();
    let mut version = good.clone();
    version[MAGIC.len()] ^= 1;
    let mut flipped = good.clone();
    let middle = flipped.len() / 2;
    flipped[middle] ^= 0x55;
    for (what, bytes) in [
        ("empty", Vec::new()),
        ("garbage", b"not a cache".to_vec()),
        ("truncated", good[..good.len() / 2].to_vec()),
        ("version", version),
        ("flipped", flipped),
    ] {
        std::fs::write(&file, bytes).unwrap();
        assert!(!cached(&dir), "{what}");
        assert!(load(&manifest).project == first.project, "{what}");
        assert!(cached(&dir), "{what}: written again");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn another_build_does_not_read_the_cache() {
    let (dir, manifest, _) = aged_folder("build");
    load(&manifest);
    let listing = listing(&dir).unwrap();
    let bytes = std::fs::read(dir.join(CACHE)).unwrap();
    let mut stamps: Stamps = serde_json::from_slice(sections(&bytes).unwrap()["stamps"]).unwrap();
    stamps.build = "0.0.0".into();
    let others = sections(&bytes).unwrap();
    let image = image(&[("stamps", serde_json::to_vec(&stamps).unwrap()), ("project", others["project"].to_vec()), ("pages", others["pages"].to_vec()), ("results", b"2.11".to_vec())]);
    std::fs::write(dir.join(CACHE), image).unwrap();
    assert!(read(&dir, &listing, false).is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_cache_is_no_part_of_the_project() {
    let (dir, manifest, _) = aged_folder("outside");
    let folder = ProjectFolder::open(&manifest).unwrap();
    let loaded = folder.load().unwrap();
    assert!(dir.join(".cache/open.bin").is_file());
    assert!(IGNORE.lines().any(|l| l == ".cache/"), "git ignores it");
    assert!(volatile(".cache/open.bin"));
    assert!(changed_outside(&manifest).is_empty());
    let bytes = folder.archive_with(&loaded.project, &ArchiveOptions::default(), Vec::new()).unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("open.bin"));
    // A save over a folder with a cache keeps working, and the next open reads the files that changed.
    let mut edited = loaded.project.clone();
    edited.info.description = "Changed".into();
    assert!(folder.save(&edited).unwrap().changed > 0);
    assert_eq!(load(&manifest).project.info.description, "Changed");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A project of `pages` pages with some devices on each.
fn project_of(pages: usize) -> Project {
    crate::sample::bench_project(pages, 1)
}

#[test]
fn many_pages_come_back_in_their_order() {
    let dir = temp_dir("many");
    let prj = project_of(60);
    let manifest = dir.join("many.oecproj");
    ProjectFolder::create_at(&manifest, &prj).unwrap();
    let first = load(&manifest);
    let (again, _) = read(&dir, &listing(&dir).unwrap(), false).unwrap();
    assert!(again.project == first.project);
    assert!(first.project.pages.len() >= 60);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_hit_binds_devices_and_cables_like_a_load_of_the_files() {
    let (dir, manifest, _) = aged_folder("bound");
    let first = load(&manifest);
    let (again, _) = read(&dir, &listing(&dir).unwrap(), false).unwrap();
    assert_eq!(again.project.refs_agree(), (true, true));
    assert_eq!(again.project.refs_agree(), first.project.refs_agree());
    let ids = |p: &Project| p.pages.iter().flat_map(|pg| pg.symbols.iter().map(|s| (s.device.id(), s.cable_ref.id()))).collect::<Vec<_>>();
    assert!(ids(&first.project).iter().any(|(d, _)| d.is_some()), "the demo has bound devices");
    assert_eq!(ids(&again.project), ids(&first.project));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn another_format_does_not_read_the_cache() {
    let (dir, manifest, _) = aged_folder("format");
    load(&manifest);
    let listing = listing(&dir).unwrap();
    let bytes = std::fs::read(dir.join(CACHE)).unwrap();
    let others = sections(&bytes).unwrap();
    let mut stamps: Stamps = serde_json::from_slice(others["stamps"]).unwrap();
    assert_eq!(stamps.format, format());
    stamps.format.0 += 1;
    std::fs::write(dir.join(CACHE), image(&[("stamps", serde_json::to_vec(&stamps).unwrap()), ("project", others["project"].to_vec()), ("pages", others["pages"].to_vec())])).unwrap();
    assert!(read(&dir, &listing, false).is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_document_with_a_new_time_invalidates_the_cache() {
    let (dir, manifest, _) = aged_folder("document");
    load(&manifest);
    assert!(cached(&dir));
    let path = walk(&dir.join("documents")).into_iter().next().unwrap();
    set_time(&path, SystemTime::now() - Duration::from_secs(60));
    assert!(!cached(&dir));
    let _ = std::fs::remove_dir_all(&dir);
}
