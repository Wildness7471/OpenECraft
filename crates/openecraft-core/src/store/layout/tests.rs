use super::*;
use crate::document::Document;
use crate::model::{Page, PageKind};
use crate::sample::demo_project;
use crate::store::conformance;
use crate::zip::ZipWriter;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openecraft-layout-{}-{name}", std::process::id()));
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

/// The demo as the JSON of an older format.
fn old_json(format: u32) -> String {
    let mut v: serde_json::Value = serde_json::from_str(&demo_project().to_json()).unwrap();
    v["format"] = format.into();
    serde_json::to_string(&v).unwrap()
}

#[test]
fn manifests_are_known_by_their_extension() {
    assert!(is_manifest(Path::new("plant/Plant.oecproj")) && is_manifest(Path::new("PLANT.OECPROJ")));
    assert!(!is_manifest(Path::new("plant.oecp")) && !is_manifest(Path::new("plant.oec")));
}

#[test]
fn a_project_round_trips_through_a_folder() {
    let dir = temp_dir("round-trip").join("plant");
    let prj = with_document();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    let manifest = dir.join(format!("{}.oecproj", file_stem(&prj.info.name)));
    assert!(manifest.is_file() && dir.join("models").is_dir() && dir.join("pages").is_dir());
    assert!(dir.join(".gitattributes").is_file() && dir.join("project.json").is_file());
    // The embedded file is in documents/ by its hash.
    let docs: Vec<_> = std::fs::read_dir(dir.join("documents")).unwrap().flatten().collect();
    assert_eq!(docs.len(), 1);
    assert!(docs[0].file_name().to_string_lossy().ends_with(".pdf") && !dir.join("files").exists());

    let reopened = ProjectFolder::open(&manifest).unwrap();
    assert_eq!(reopened, folder);
    assert_eq!((reopened.manifest.name.as_str(), reopened.manifest.format), (prj.info.name.as_str(), crate::model::FORMAT));
    assert_eq!(reopened.manifest.id.len(), 32);
    assert_eq!(reopened.manifest.standards, ["general"]);
    let loaded = reopened.load().unwrap();
    assert!(loaded.project == prj && !loaded.conversion.converted());
    // The same project changes no file; an edit changes one page; a removed page loses its file.
    assert_eq!(reopened.save(&prj).unwrap().changed, 0);
    let mut edited = prj.clone();
    edited.pages[0].name.push_str(" (edited)");
    assert_eq!(reopened.save(&edited).unwrap().changed, 1);
    edited.pages.remove(1);
    assert!(reopened.save(&edited).unwrap().changed >= 1);
    assert!(reopened.load().unwrap().project == edited);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn a_folder_of_others_is_not_taken() {
    let dir = temp_dir("not-empty");
    std::fs::write(dir.join("notes.txt"), "mine").unwrap();
    assert!(ProjectFolder::create(&dir, &demo_project()).is_err());
    assert_eq!(std::fs::read_to_string(dir.join("notes.txt")).unwrap(), "mine");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_newer_layout_is_refused() {
    let dir = temp_dir("newer");
    let manifest = dir.join("a.oecproj");
    std::fs::write(&manifest, format!("{{\"layout\": {}}}", FOLDER_LAYOUT + 1)).unwrap();
    assert!(ProjectFolder::open(&manifest).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn old_files_become_a_folder_with_a_backup() {
    let dir = temp_dir("import");
    let prj = with_document();
    // .oec of format 2: converted, so the original is backed up.
    let oec = dir.join("old.oec");
    std::fs::write(&oec, old_json(2)).unwrap();
    let (folder, conv, backup) = ProjectFolder::import(&oec, &dir.join("from-oec")).unwrap();
    assert!(conv.converted() && conv.from == 2);
    assert!(backup.is_some_and(|b| b.is_file()) && oec.is_file());
    assert_eq!(folder.load().unwrap().project.pages.len(), demo_project().pages.len());
    // .oec of the current format: no conversion, no backup.
    let current = dir.join("current.oec");
    std::fs::write(&current, prj.to_json()).unwrap();
    let (folder, conv, backup) = ProjectFolder::import(&current, &dir.join("from-current")).unwrap();
    assert!(!conv.converted() && backup.is_none());
    assert!(folder.load().unwrap().project == prj);
    // .oecz of this version and of version 1 (one project file, format 2).
    let oecz = dir.join("new.oecz");
    std::fs::write(&oecz, archive::archive_with(&prj, &Default::default(), Vec::new())).unwrap();
    let (folder, conv, _) = ProjectFolder::import(&oecz, &dir.join("from-oecz")).unwrap();
    assert!(!conv.converted() && folder.load().unwrap().project.pages.len() == prj.pages.len());
    let mut zip = ZipWriter::new("2026-01-01");
    zip.add("project.oec", old_json(2).as_bytes());
    zip.add("manifest.json", b"{\"version\": 1}");
    let v1 = dir.join("v1.oecz");
    std::fs::write(&v1, zip.finish()).unwrap();
    let (folder, conv, backup) = ProjectFolder::import(&v1, &dir.join("from-v1")).unwrap();
    assert!(conv.from == 2 && backup.is_some_and(|b| b.is_file()));
    assert_eq!(folder.load().unwrap().project.pages.len(), demo_project().pages.len());
    // .oecp split project.
    let index = dir.join("split").join("plant.oecp");
    split_folder::save(&index, &prj).unwrap();
    let (folder, conv, backup) = ProjectFolder::import(&index, &dir.join("from-split")).unwrap();
    assert!(!conv.converted() && backup.is_none());
    assert!(folder.load().unwrap().project == prj);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_folder_exports_to_an_oec_file_that_still_opens() {
    let dir = temp_dir("export");
    let prj = with_document();
    let folder = ProjectFolder::create(&dir.join("plant"), &prj).unwrap();
    let file = dir.join("out.oec");
    folder.export(&file).unwrap();
    let (back, conv) = archive::read_project(&std::fs::read(&file).unwrap()).unwrap();
    assert!(back == prj && !conv.converted());
    let _ = std::fs::remove_dir_all(&dir);
}

fn page_files(dir: &Path) -> Vec<PathBuf> {
    walk(&dir.join("pages"))
}

#[test]
fn changes_of_others_survive_a_save() {
    let dir = temp_dir("foreign").join("plant");
    let prj = demo_project();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    let mut mine = folder.load().unwrap().project;
    let files = page_files(&dir);
    // Another program (a pull) changes one page, adds one and the project is saved meanwhile.
    let changed = std::fs::read_to_string(&files[0]).unwrap().replacen("\"name\"", "\"name\": \"x\", \"name_was\"", 1);
    std::fs::write(&files[0], &changed).unwrap();
    std::fs::write(dir.join("pages").join("999999.json"), "{}").unwrap();
    mine.info.name.push_str(" (mine)");
    let saved = folder.save(&mine).unwrap();
    assert_eq!(saved.foreign, 2, "the changed and the new page");
    assert_eq!(std::fs::read_to_string(&files[0]).unwrap(), changed);
    assert!(dir.join("pages").join("999999.json").is_file());
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn a_replaced_document_is_removed_and_not_read() {
    let dir = temp_dir("documents").join("plant");
    let prj = with_document();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    let mut mine = folder.load().unwrap().project;
    let page = mine.pages.iter_mut().find(|p| p.document.is_some()).unwrap();
    page.document = Some(Document::new("sheet.pdf", b"%PDF-1.4 replaced"));
    assert!(folder.save(&mine).unwrap().changed >= 1);
    let names: Vec<_> = std::fs::read_dir(dir.join("documents")).unwrap().flatten().collect();
    assert_eq!(names.len(), 1, "the old file is gone");
    // A file nobody names is not read.
    std::fs::write(dir.join("documents").join("orphan.pdf"), b"x").unwrap();
    assert!(folder.load().unwrap().project == mine);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn a_converted_folder_is_backed_up_as_a_whole() {
    let dir = temp_dir("backup").join("plant");
    let folder = ProjectFolder::create(&dir, &with_document()).unwrap();
    // Make the project of the folder look like an older format.
    let index = dir.join("project.json");
    let mut json: serde_json::Value = serde_json::from_slice(&std::fs::read(&index).unwrap()).unwrap();
    json["project"]["format"] = 2.into();
    let old = serde_json::to_string_pretty(&json).unwrap();
    std::fs::write(&index, &old).unwrap();
    let loaded = folder.load().unwrap();
    assert!(loaded.conversion.converted());
    let backup = backup_original(&dir.join("x.oecproj"), &loaded.conversion).unwrap().unwrap();
    assert_eq!(std::fs::read_to_string(backup.join("project.json")).unwrap(), old);
    assert!(backup.join("documents").is_dir());
    // A folder in the current format needs none.
    let current = ProjectFolder::create(&dir.parent().unwrap().join("current"), &demo_project()).unwrap();
    assert!(backup_original(&current.manifest_path, &current.load().unwrap().conversion).unwrap().is_none());
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn a_chosen_manifest_gets_a_folder_of_its_own() {
    let dir = temp_dir("place");
    assert_eq!(place(&dir.join("a.oecproj")), dir.join("a.oecproj"));
    std::fs::write(dir.join("other.txt"), "x").unwrap();
    assert_eq!(place(&dir.join("a")), dir.join("a").join("a.oecproj"));
    let _ = std::fs::remove_dir_all(&dir);
}

fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut z = ZipWriter::new("2026-12-01");
    for (name, content) in entries {
        z.add(name, content);
    }
    z.finish()
}

#[test]
fn a_folder_round_trips_through_an_archive() {
    let base = temp_dir("oecz");
    let prj = with_document();
    let dir = base.join("plant");
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    // Files that belong to the folder and files that never go into an archive.
    std::fs::create_dir_all(dir.join("library")).unwrap();
    std::fs::write(dir.join("library/macro.json"), b"{}").unwrap();
    std::fs::write(dir.join("models/part.stl"), b"solid").unwrap();
    for name in [".lock", "pages/p.json.tmp", "models/x.db-journal", ".cache/c", "output/o.pdf", "history/h.json"] {
        std::fs::create_dir_all(dir.join(name).parent().unwrap()).unwrap();
        std::fs::write(dir.join(name), "x").unwrap();
    }
    let opts = ArchiveOptions { comment: "Handover".into(), date: "2026-12-01".into(), pdf: Some(|_, _| "%PDF-1.4 test".into()), compact: false };
    let bytes = folder.archive_with(&prj, &opts, Vec::new()).unwrap();
    let info = archive::manifest(&bytes).unwrap();
    assert_eq!((info.version, info.name.as_str(), info.pages), (archive::ARCHIVE_VERSION, prj.info.name.as_str(), prj.pages.len()));
    for gone in [".lock", ".tmp", "journal", ".cache", "output/", "history/"] {
        assert!(!info.files.iter().any(|f| f.contains(gone)), "{gone}");
    }
    for kept in ["project.json", "library/macro.json", "models/part.stl", ".gitignore", "project.pdf"] {
        assert!(info.files.iter().any(|f| f == kept), "{kept}");
    }
    assert!(info.files.iter().any(|f| f.starts_with("documents/")) && !info.files.iter().any(|f| f.starts_with("files/")));
    let names: Vec<String> = zip::read_zip(&bytes).unwrap().into_iter().map(|(n, _)| n).collect();
    assert!(!names.iter().any(|n| n.contains(".lock") || n.contains(".tmp") || n.contains("history/")));

    let copy = base.join("copy");
    let (unpacked, conv) = ProjectFolder::unpack(&bytes, &copy).unwrap();
    assert!(!conv.converted());
    assert_eq!(unpacked.manifest, folder.manifest);
    assert!(unpacked.load().unwrap().project == prj);
    assert_eq!(std::fs::read(copy.join("library/macro.json")).unwrap(), b"{}");
    assert!(!copy.join(".lock").exists() && !copy.join("output").exists() && !copy.join("manifest.json").exists() && !copy.join("project.pdf").exists());
    // The archive is read as a project too.
    let (back, m, _) = archive::restore(&bytes).unwrap();
    assert!(back == prj && m.version == archive::ARCHIVE_VERSION);
    // An import of the archive keeps the id.
    let file = base.join("plant.oecz");
    std::fs::write(&file, &bytes).unwrap();
    let (imported, _, backup) = ProjectFolder::import(&file, &base.join("imported")).unwrap();
    assert!(backup.is_none() && imported.manifest == folder.manifest);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn unpacking_needs_an_empty_folder_and_safe_names() {
    let base = temp_dir("oecz-refuse");
    let prj = with_document();
    let folder = ProjectFolder::create(&base.join("plant"), &prj).unwrap();
    let bytes = folder.archive_with(&prj, &ArchiveOptions::default(), Vec::new()).unwrap();
    let busy = base.join("busy");
    std::fs::create_dir_all(&busy).unwrap();
    std::fs::write(busy.join("mine.txt"), "keep").unwrap();
    assert!(ProjectFolder::unpack(&bytes, &busy).unwrap_err().contains("not empty"));
    assert_eq!(std::fs::read_to_string(busy.join("mine.txt")).unwrap(), "keep");
    for name in ["../evil.txt", "pages/../../evil.txt", "/evil.txt", "C:/evil.txt", "pages\\evil.json"] {
        let evil = zip_of(&[("Plant.oecproj", b"{}"), (name, b"x")]);
        let target = base.join("evil");
        assert!(ProjectFolder::unpack(&evil, &target).unwrap_err().contains("leaves the folder"), "{name}");
        assert!(!target.exists() && !base.join("evil.txt").exists());
    }
    assert!(ProjectFolder::unpack(&zip_of(&[("a.txt", b"x")]), &base.join("none")).is_err());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn unpacking_skips_directory_entries_and_refuses_a_newer_archive() {
    let base = temp_dir("oecz-dirs");
    let prj = with_document();
    let folder = ProjectFolder::create(&base.join("plant"), &prj).unwrap();
    let bytes = folder.archive_with(&prj, &ArchiveOptions::default(), Vec::new()).unwrap();
    let entries = crate::zip::read_zip(&bytes).unwrap();
    let mut all: Vec<(&str, &[u8])> = vec![("pages/", b""), ("models/", b"")];
    all.extend(entries.iter().map(|(n, b)| (n.as_str(), b.as_slice())));
    let (opened, _) = ProjectFolder::unpack(&zip_of(&all), &base.join("copy")).unwrap();
    assert_eq!(opened.manifest, folder.manifest);
    let newer = zip_of(&[("manifest.json", br#"{"version":99}"#), ("Plant.oecproj", b"{}")]);
    let target = base.join("newer");
    assert!(ProjectFolder::unpack(&newer, &target).unwrap_err().contains("newer version"));
    assert!(!target.exists());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn older_archives_are_still_read() {
    let prj = demo_project();
    let bytes = archive::archive_with(&prj, &ArchiveOptions::default(), Vec::new());
    assert_eq!(archive::manifest(&bytes).unwrap().version, 2);
    assert!(archive::restore(&bytes).unwrap().0 == prj);
    let v1 = zip_of(&[("project.oec", prj.to_json().as_bytes())]);
    assert!(archive::read_project(&v1).unwrap().0 == prj);
}

/// The demo with two title blocks (not in the order of their names) and a plot frame.
fn with_items() -> Project {
    let mut prj = demo_project();
    for name in ["TB2", "TB1"] {
        prj.forms.title_blocks.push(crate::model::forms::Form { name: name.into(), ..Default::default() });
    }
    prj.forms.frames.push(serde_json::from_str(r#"{"name": "F1"}"#).unwrap());
    prj
}

fn library_files(dir: &Path) -> Vec<String> {
    walk(&dir.join("library")).iter().map(|p| rel_path(dir, p)).collect()
}

/// The file of the first part in `data/parts/`.
fn part_file(dir: &Path) -> String {
    walk(&dir.join("data/parts")).iter().map(|p| rel_path(dir, p)).find(|f| !f.ends_with("/order.json")).unwrap()
}

fn disk(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    walk(dir).iter().map(|p| (rel_path(dir, p), p)).filter(|(r, _)| !r.starts_with(".session/") && !r.starts_with(".cache/")).map(|(r, p)| (r, std::fs::read(p).unwrap())).collect()
}

/// Makes the folder look as an older version wrote it: the items in the data files.
fn without_library(dir: &Path, prj: &Project) {
    let _ = std::fs::remove_dir_all(dir.join("library"));
    for (name, content) in storage::split(prj).unwrap().into_iter().filter(|(n, _)| n.starts_with("data/")) {
        std::fs::create_dir_all(dir.join(&name).parent().unwrap()).unwrap();
        std::fs::write(dir.join(name), content).unwrap();
    }
}

#[test]
fn library_items_are_files_with_stable_bytes() {
    let dir = temp_dir("library").join("plant");
    let prj = with_items();
    assert!(!prj.parts.is_empty());
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    let files = library_files(&dir);
    for kind in ["title_block", "plot_frame"] {
        assert!(files.iter().any(|f| f.starts_with(&format!("library/general/{kind}/"))), "{kind}");
    }
    assert!(files.iter().any(|f| f == "library/general/title_block.order.json"));
    // The items are out of the data files; the parts are files of `data/parts/`, no library items.
    assert!(!library_files(&dir).iter().any(|f| f.starts_with("library/general/part/")) && dir.join("data/parts").is_dir());
    let forms = std::fs::read_to_string(dir.join("data/forms.json")).unwrap();
    assert!(!forms.contains("title_blocks") && !forms.contains("TB1"));
    // The envelope: the canonical order of the keys, one value per line.
    let item = files.iter().find(|f| f.starts_with("library/general/title_block/")).unwrap();
    let text = std::fs::read_to_string(dir.join(item)).unwrap();
    let keys: Vec<&str> = text.lines().filter(|l| l.starts_with("  \"")).map(|l| l.trim().split('"').nth(1).unwrap()).collect();
    assert_eq!(keys, ["id", "name", "format", "kind", "standard", "key", "item"]);
    assert!(text.lines().count() > 10 && text.ends_with("}\n"));
    // Reload equal (also the order of the title blocks); a repeated save changes nothing.
    let before = disk(&dir);
    let loaded = folder.load().unwrap();
    assert!(loaded.project == prj);
    assert_eq!(loaded.project.forms.title_blocks.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["TB2", "TB1"]);
    assert_eq!(folder.save(&prj).unwrap().changed, 0);
    assert_eq!(disk(&dir), before);
    // Only the item that changed is rewritten.
    let mut edited = prj.clone();
    edited.parts[0].description.push_str(" (edited)");
    assert_eq!(folder.save(&edited).unwrap().changed, 1);
    assert!(folder.load().unwrap().project == edited);
    // A removed item loses its file.
    let removed = edited.parts.remove(0);
    edited.forms.frames.clear();
    folder.save(&edited).unwrap();
    assert!(folder.load().unwrap().project == edited);
    assert!(!library_files(&dir).iter().any(|f| f.contains("plot_frame")) && !dir.join(storage::parts::path(&removed.number)).exists());
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn a_folder_without_a_library_opens_and_migrates_on_save() {
    let dir = temp_dir("library-old").join("plant");
    let prj = with_items();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    without_library(&dir, &prj);
    assert!(dir.join("data/parts").is_dir() && !dir.join("library").exists());
    let reopened = ProjectFolder::open(&dir.join(format!("{}.oecproj", file_stem(&prj.info.name)))).unwrap();
    assert!(reopened.load().unwrap().project == prj);
    let saved = reopened.save(&prj).unwrap();
    assert!(saved.changed > 0 && saved.foreign == 0);
    assert!(library_files(&dir).len() > 3);
    assert!(folder.load().unwrap().project == prj);
    assert_eq!(folder.save(&prj).unwrap().changed, 0);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn a_leftover_temporary_file_is_ignored_and_a_stray_file_kept() {
    let dir = temp_dir("library-tmp").join("plant");
    let prj = with_items();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    let part = part_file(&dir);
    std::fs::write(dir.join(format!("{part}.tmp")), "{ half").unwrap();
    std::fs::create_dir_all(dir.join("library/other/part")).unwrap();
    std::fs::write(dir.join("library/other/part/x.json"), "{}").unwrap();
    std::fs::write(dir.join("library/macro.json"), "{}").unwrap();
    assert!(folder.load().unwrap().project == prj);
    let mut edited = prj.clone();
    edited.parts.clear();
    assert_eq!(folder.save(&edited).unwrap().foreign, 0);
    assert!(folder.load().unwrap().project == edited);
    assert!(dir.join("library/other/part/x.json").is_file() && dir.join("library/macro.json").is_file());
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn an_item_file_changed_by_another_program_survives_a_save() {
    let dir = temp_dir("library-foreign").join("plant");
    let prj = with_items();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    let mut mine = folder.load().unwrap().project;
    let part = part_file(&dir);
    let theirs = std::fs::read_to_string(dir.join(&part)).unwrap().replacen("\"name\": \"", "\"name\": \"theirs ", 1);
    std::fs::write(dir.join(&part), &theirs).unwrap();
    // The project changes the same item; another item is dropped.
    mine.parts[0].description.push_str(" (mine)");
    mine.forms.frames.clear();
    let saved = folder.save(&mine).unwrap();
    assert_eq!(saved.foreign, 1);
    assert_eq!(std::fs::read_to_string(dir.join(&part)).unwrap(), theirs);
    assert!(!library_files(&dir).iter().any(|f| f.contains("plot_frame")));
    // A new item file of another program is counted and kept as well.
    let added = format!("{}/zzz.json", part.rsplit_once('/').unwrap().0);
    std::fs::write(dir.join(&added), "{}").unwrap();
    assert_eq!(folder.save(&mine).unwrap().foreign, 2);
    assert!(dir.join(&added).is_file());
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn commits_write_library_files_and_move_old_items() {
    let dir = temp_dir("library-commit").join("plant");
    let prj = with_items();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    let mut edited = folder.load().unwrap().project;
    edited.parts[0].description.push_str(" (edited)");
    edited.forms.title_blocks.remove(0);
    edited.forms.title_blocks[0].name = "TB3".into();
    let saved = folder.commit(&crate::store::Changeset::between(Some(&prj), &edited).unwrap()).unwrap();
    assert_eq!(saved.foreign, 0);
    assert!(folder.load().unwrap().project == edited);
    assert_eq!(library_files(&dir).iter().filter(|f| f.starts_with("library/general/title_block/")).count(), 1);
    // A folder written before: the commit of one part moves it, the others stay readable.
    let old = temp_dir("library-commit-old").join("plant");
    let again = ProjectFolder::create(&old, &prj).unwrap();
    without_library(&old, &prj);
    let mut changed = again.load().unwrap().project;
    changed.parts[0].description.push_str(" (edited)");
    again.commit(&crate::store::Changeset::between(Some(&prj), &changed).unwrap()).unwrap();
    assert!(again.load().unwrap().project == changed);
    let last = changed.clone();
    changed.parts.remove(0);
    again.commit(&crate::store::Changeset::between(Some(&last), &changed).unwrap()).unwrap();
    assert!(again.load().unwrap().project == changed);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    let _ = std::fs::remove_dir_all(old.parent().unwrap());
}

#[test]
fn a_commit_of_forms_keeps_their_other_fields_and_macros_are_files() {
    let dir = temp_dir("library-forms-fields").join("plant");
    let mut prj = with_items();
    prj.forms.default_title_block = "TB1".into();
    prj.layout.macros.push(crate::panel::PanelMacro { name: "Row".into(), ..Default::default() });
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    assert!(library_files(&dir).iter().any(|f| f.starts_with("library/general/macro/")));
    let mut edited = folder.load().unwrap().project;
    assert!(edited == prj);
    edited.forms.title_blocks[0].name = "TB3".into();
    folder.commit(&crate::store::Changeset::between(Some(&prj), &edited).unwrap()).unwrap();
    assert!(dir.join("data/forms.json").exists());
    assert!(folder.load().unwrap().project == edited);
    let last = edited.clone();
    edited.layout.macros.clear();
    folder.commit(&crate::store::Changeset::between(Some(&last), &edited).unwrap()).unwrap();
    assert!(!library_files(&dir).iter().any(|f| f.starts_with("library/general/macro/")));
    assert!(folder.load().unwrap().project == edited);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn library_items_round_trip_through_an_archive() {
    let base = temp_dir("library-oecz");
    let prj = with_items();
    let dir = base.join("plant");
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    let mut edited = prj.clone();
    edited.parts[0].description.push_str(" (unsaved)");
    // The archive holds the items of the project it is made of, not those on disk.
    let bytes = folder.archive_with(&edited, &ArchiveOptions::default(), Vec::new()).unwrap();
    let names: Vec<String> = zip::read_zip(&bytes).unwrap().into_iter().map(|(n, _)| n).collect();
    assert!(names.iter().any(|n| n.starts_with("data/parts/")) && !names.iter().any(|n| n.starts_with("library/general/part/")));
    let copy = base.join("copy");
    let (unpacked, _) = ProjectFolder::unpack(&bytes, &copy).unwrap();
    assert!(unpacked.load().unwrap().project == edited);
    assert_eq!(library_files(&copy).len(), names.iter().filter(|n| n.starts_with("library/")).count());
    assert!(archive::restore(&bytes).unwrap().0 == edited);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn a_failed_library_write_leaves_the_items_in_the_data_files() {
    let dir = temp_dir("library-order").join("plant");
    let prj = with_items();
    ProjectFolder::create(&dir, &prj).unwrap();
    without_library(&dir, &prj);
    let before = disk(&dir);
    // A file where the folder goes: every library write fails.
    std::fs::write(dir.join("library"), b"x").unwrap();
    let folder = ProjectFolder::open(&dir.join(format!("{}.oecproj", file_stem(&prj.info.name)))).unwrap();
    assert!(folder.save(&prj).is_err());
    let after = disk(&dir);
    for name in before.keys().filter(|n| n.starts_with("data/")) {
        assert_eq!(after.get(name), before.get(name), "{name}");
    }
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn a_folder_with_library_files_needs_the_newer_layout() {
    let dir = temp_dir("library-layout").join("plant");
    let prj = with_items();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    assert_eq!(folder.manifest.layout, LIBRARY_LAYOUT, "only kinds of layout 3");
    assert_eq!((LIBRARY_LAYOUT, FOLDER_LAYOUT), (3, 5));
    assert_eq!(storage::LAYOUT, 2, "the split and archive formats share the version of the folder");
    let path = dir.join(format!("{}.oecproj", file_stem(&prj.info.name)));
    // A folder written before the library files is still read and gets the new version with them.
    without_library(&dir, &prj);
    std::fs::write(&path, r#"{"layout": 1}"#).unwrap();
    let old = ProjectFolder::open(&path).unwrap();
    old.save(&prj).unwrap();
    assert_eq!(ProjectFolder::open(&path).unwrap().manifest.layout, LIBRARY_LAYOUT);
    // A layer, a plot style, a report form or a dictionary entry needs layout 4.
    let mut more = prj.clone();
    more.layers.push(serde_json::from_str(r#"{"name": "Notes"}"#).unwrap());
    old.save(&more).unwrap();
    assert_eq!(ProjectFolder::open(&path).unwrap().manifest.layout, KINDS_LAYOUT);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn removing_the_only_arrangement_removes_its_library_file() {
    let dir = temp_dir("library-arrangement").join("plant");
    let mut prj = demo_project();
    prj.property_db = Default::default();
    prj.property_db.schemes.push(crate::model::props::Scheme { name: "Only".into(), pin_labels: Some(Default::default()), ..Default::default() });
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    assert!(library_files(&dir).iter().any(|f| f.starts_with("library/general/property_scheme/")));
    let mut edited = folder.load().unwrap().project;
    edited.property_db.schemes.clear();
    folder.commit(&crate::store::Changeset::between(Some(&prj), &edited).unwrap()).unwrap();
    assert!(!library_files(&dir).iter().any(|f| f.starts_with("library/general/property_scheme/")), "{:?}", library_files(&dir));
    assert!(folder.load().unwrap().project == edited);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn a_new_folder_has_no_database_and_the_ignore_and_attribute_files() {
    let dir = temp_dir("no-database").join("plant");
    ProjectFolder::create(&dir, &demo_project()).unwrap();
    assert!(!dir.join("project.oecdb").exists());
    let ignore = std::fs::read_to_string(dir.join(".gitignore")).unwrap();
    for line in ["journal/", ".cache/", ".session/", ".save/", ".lock", "output/", "backup.oecz"] {
        assert!(ignore.lines().any(|l| l == line), "{line}");
    }
    assert!(!ignore.lines().any(|l| l.starts_with("history")) && !ignore.contains("oecdb"));
    let attributes = std::fs::read_to_string(dir.join(".gitattributes")).unwrap();
    assert!(attributes.lines().any(|l| l == "history/** -text") && attributes.lines().any(|l| l == "*.jsonl -text"));
    assert!(!attributes.contains("oecdb"));
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn a_database_of_an_earlier_build_is_ignored_when_the_split_files_are_there() {
    let dir = temp_dir("database-ignored").join("plant");
    let prj = demo_project();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    std::fs::write(dir.join("project.oecdb"), b"SQLite format 3").unwrap();
    assert!(folder.load().unwrap().project == prj);
    let mut edited = prj.clone();
    edited.pages[0].name.push_str(" (edited)");
    folder.save(&edited).unwrap();
    assert!(folder.load().unwrap().project == edited);
    assert_eq!(std::fs::read(dir.join("project.oecdb")).unwrap(), b"SQLite format 3");
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn a_save_stopped_midway_leaves_the_old_project() {
    let dir = temp_dir("stopped-save").join("plant");
    let prj = demo_project();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    let mut new = prj.clone();
    let id = new.new_id();
    new.pages.push(Page::new(id, "9", "Added", PageKind::Schematic));
    let old_files = storage::split(&prj).unwrap();
    let added: Vec<String> = storage::split(&new).unwrap().into_keys().filter(|n| !old_files.contains_key(n)).collect();
    assert!(!added.is_empty());
    // A folder where a file of the new page belongs: its write fails before the index is written.
    for name in &added {
        std::fs::create_dir_all(dir.join(disk_name(name))).unwrap();
    }
    assert!(folder.save(&new).is_err());
    // The record files come before the index, so the counter of new IDs may have moved on; the rest is the old project.
    let mut got = folder.load().unwrap().project;
    assert!(got.next_id >= prj.next_id);
    got.next_id = prj.next_id;
    assert!(got == prj);
    for name in &added {
        std::fs::remove_dir_all(dir.join(disk_name(name))).unwrap();
    }
    folder.save(&new).unwrap();
    assert!(folder.load().unwrap().project == new);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn the_project_folder_store_conforms() {
    let dir = temp_dir("store-split");
    let demo = demo_project();
    let (count, path) = (std::cell::Cell::new(0), |n: usize| dir.join(n.to_string()).join("Plant.oecproj"));
    conformance::suite(
        &demo,
        |prj| {
            count.set(count.get() + 1);
            ProjectFolderStore::create(&path(count.get()), prj).unwrap()
        },
        |_| ProjectFolderStore::open(&path(count.get())).unwrap(),
    );
    count.set(100);
    conformance::foreign_change(
        &demo,
        |prj| {
            count.set(count.get() + 1);
            ProjectFolderStore::create(&path(count.get()), prj).unwrap()
        },
        |_, page, theirs| std::fs::write(path(count.get()).parent().unwrap().join(page), theirs).unwrap(),
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_project_folder_store_conforms_on_a_memory_file_system() {
    let root = PathBuf::from("/memory-store-layout");
    let _mount = storage::fs::mount(&root, std::sync::Arc::new(storage::fs::Memory::new()));
    let demo = demo_project();
    let (count, path) = (std::cell::Cell::new(0), |n: usize| root.join(n.to_string()).join("Plant.oecproj"));
    let make = |prj: &Project| {
        count.set(count.get() + 1);
        ProjectFolderStore::create(&path(count.get()), prj).unwrap()
    };
    conformance::suite(&demo, make, |_| ProjectFolderStore::open(&path(count.get())).unwrap());
    count.set(100);
    conformance::foreign_change(&demo, make, |_, page, theirs| storage::fs::write(path(count.get()).parent().unwrap().join(page), theirs).unwrap());
    assert!(!std::fs::exists(&root).unwrap_or(false), "nothing reached the disk");
}

#[test]
fn a_folder_with_the_parts_as_library_files_opens_and_is_rewritten_by_its_first_save() {
    let dir = temp_dir("library-parts-old").join("plant");
    let prj = with_items();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    // The files of an earlier version: a library file per part and the order of the parts.
    let _ = std::fs::remove_dir_all(dir.join("data/parts"));
    let stems: Vec<String> = prj.parts.iter().map(|p| storage::file_stem(&p.number)).collect();
    std::fs::create_dir_all(dir.join("library/general/part")).unwrap();
    for (part, stem) in prj.parts.iter().zip(&stems) {
        let file = storage::library::part_file(&part.number, serde_json::to_value(part).unwrap()).unwrap();
        std::fs::write(dir.join(format!("library/general/part/{stem}.json")), file).unwrap();
    }
    std::fs::write(dir.join("library/general/part.order.json"), serde_json::to_vec(&stems).unwrap()).unwrap();
    assert!(folder.load().unwrap().project == prj);
    let saved = folder.save(&prj).unwrap();
    assert!(saved.changed > 0 && saved.foreign == 0);
    assert!(!library_files(&dir).iter().any(|f| f.starts_with("library/general/part")));
    assert!(prj.parts.iter().all(|p| dir.join(storage::parts::path(&p.number)).is_file()));
    assert!(folder.load().unwrap().project == prj);
    assert_eq!(folder.save(&prj).unwrap().changed, 0);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn part_files_keep_their_names_on_the_disk() {
    let dir = temp_dir("part-names").join("plant");
    let mut prj = demo_project();
    // Prefixes that differ only in case, trailing spaces and dots, reserved names, escaped characters.
    let numbers = ["ACME.AB", "acme.CD", "Acme.EF", "ACME .1", "ACME.X ", "ACME.X.", "CON.1", "ACME.NUL", "ACME.CON .1", "ACME.A/B:C", "ACME.%41"];
    prj.parts = numbers.iter().map(|n| openecraft_parts::Part { number: (*n).into(), ..Default::default() }).collect();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    let on_disk: Vec<String> = walk(&dir.join("data/parts")).iter().map(|p| rel_path(&dir, p)).collect();
    for number in numbers {
        let path = storage::parts::path(number);
        assert!(on_disk.contains(&path), "{number}: {path} not in {on_disk:?}");
    }
    assert!(folder.load().unwrap().project == prj);
    let saved = folder.save(&prj).unwrap();
    assert_eq!((saved.changed, saved.foreign), (0, 0));
    assert!(folder.load().unwrap().project == prj);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn every_library_kind_is_stable_under_a_repeated_save_and_keeps_its_ids() {
    let dir = temp_dir("every-kind").join("plant");
    let mut prj = with_items();
    prj.property_db.functions.push(serde_json::from_str(r#"{"key": "1.10/a", "name": "Contact"}"#).unwrap());
    prj.property_db.properties.push(serde_json::from_str(r#"{"id": 65536, "key": "user.x", "name": "X"}"#).unwrap());
    prj.electrical.rule_sets.push(serde_json::from_str(r#"{"id": "client/1", "name": "Client"}"#).unwrap());
    prj.page_templates.push(serde_json::from_str(r#"{"name": "Motor"}"#).unwrap());
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    for kind in ["function_definition", "property", "rule_set", "page_template", "title_block"] {
        assert!(library_files(&dir).iter().any(|f| f.starts_with(&format!("library/general/{kind}/"))), "{kind}");
    }
    let before = disk(&dir);
    assert!(folder.load().unwrap().project == prj);
    // Saved again, also from a folder opened again: the same bytes, the same IDs.
    assert_eq!(folder.save(&prj).unwrap().changed, 0);
    assert_eq!(disk(&dir), before);
    let reopened = ProjectFolder::open(&folder.manifest_path).unwrap();
    reopened.save(&prj).unwrap();
    assert_eq!(disk(&dir), before);
    // An edit keeps the ID of the item file and of the part file.
    let id_of = |path: &str| -> String { serde_json::from_slice::<serde_json::Value>(&std::fs::read(dir.join(path)).unwrap()).unwrap()["id"].as_str().unwrap().to_string() };
    let function = library_files(&dir).into_iter().find(|f| f.starts_with("library/general/function_definition/")).unwrap();
    let part = part_file(&dir);
    let ids = (id_of(&function), id_of(&part));
    let mut edited = prj.clone();
    edited.property_db.functions[0].name = "Changed".into();
    edited.parts[0].description.push_str(" (edited)");
    folder.save(&edited).unwrap();
    assert_eq!((id_of(&function), id_of(&part)), ids);
    assert!(folder.load().unwrap().project == edited);
}

/// A project with an item of each kind of layout 4.
fn with_layout_4_kinds() -> Project {
    let mut prj = with_items();
    prj.layers.push(serde_json::from_str(r#"{"name": "Notes"}"#).unwrap());
    prj.layers.push(serde_json::from_str(r#"{"name": "Hidden", "visible": false}"#).unwrap());
    prj.plot_table = Some(crate::model::graphics::PlotTable { color_dependent: false, styles: vec![crate::model::graphics::PlotStyle { name: "Thin".into(), ..Default::default() }] });
    prj.forms.reports.insert(crate::model::ReportKind::DeviceList.into(), crate::model::forms::ReportForm { title: "Devices".into(), ..Default::default() });
    prj.languages.dictionary.insert("Motor".into(), [("de".to_string(), "Motor".to_string())].into());
    prj.languages.dictionary.insert("Pump".into(), [("de".to_string(), "Pumpe".to_string())].into());
    prj
}

#[test]
fn layers_plot_styles_forms_and_dictionaries_are_stable_files_that_commits_write_alone() {
    let dir = temp_dir("layout4-kinds").join("plant");
    let prj = with_layout_4_kinds();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    assert_eq!(folder.manifest.layout, KINDS_LAYOUT);
    for kind in ["layer", "plot_style", "report_form", "dictionary_entry"] {
        assert!(library_files(&dir).iter().any(|f| f.starts_with(&format!("library/general/{kind}/"))), "{kind}");
    }
    let index = std::fs::read_to_string(dir.join("project.json")).unwrap();
    assert!(!index.contains("Hidden") && !index.contains("Thin"));
    let before = disk(&dir);
    assert!(folder.load().unwrap().project == prj);
    assert_eq!(folder.save(&prj).unwrap().changed, 0);
    assert_eq!(disk(&dir), before);
    // A commit of one dictionary entry and one layer writes those two files only (the index is unchanged).
    let mut edited = prj.clone();
    edited.languages.dictionary.get_mut("Pump").unwrap().insert("fr".into(), "Pompe".into());
    edited.layers[1].visible = true;
    let saved = folder.commit(&crate::store::Changeset::between(Some(&prj), &edited).unwrap()).unwrap();
    let after = disk(&dir);
    // The revisions of the two items are a line in the history of the day, not counted as a project file.
    let changed: Vec<&String> = after.keys().filter(|n| !n.starts_with("history/") && before.get(*n) != after.get(*n)).collect();
    assert!(after.keys().any(|n| n.starts_with("history/library/")));
    assert_eq!(saved.changed, changed.len(), "{changed:?}");
    assert!(changed.iter().all(|n| n.starts_with("library/general/dictionary_entry/") || n.starts_with("library/general/layer/")), "{changed:?}");
    assert_eq!(changed.len(), 2, "{changed:?}");
    assert!(folder.load().unwrap().project == edited);
    // Removing the last item of a kind removes its files.
    let last = edited.clone();
    edited.layers.clear();
    edited.plot_table = None;
    edited.forms.reports.clear();
    edited.languages.dictionary.clear();
    folder.commit(&crate::store::Changeset::between(Some(&last), &edited).unwrap()).unwrap();
    assert!(!library_files(&dir).iter().any(|f| ["layer", "plot_style", "report_form", "dictionary_entry"].iter().any(|k| f.starts_with(&format!("library/general/{k}/")) || f.starts_with(&format!("library/general/{k}.order")))), "{:?}", library_files(&dir));
    assert!(folder.load().unwrap().project == edited);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn a_folder_of_layout_3_migrates_its_layers_forms_and_dictionary_on_save() {
    let dir = temp_dir("layout4-migrate").join("plant");
    let prj = with_layout_4_kinds();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    // Make it a folder of layout 3: the items in the index and the data files, no files of the new kinds.
    for name in library_files(&dir).into_iter().filter(|f| ["layer", "plot_style", "report_form", "dictionary_entry"].iter().any(|k| f.starts_with(&format!("library/general/{k}")))) {
        std::fs::remove_file(dir.join(name)).unwrap();
    }
    let all = storage::split(&prj).unwrap();
    for name in ["project.oecp", "data/forms.json", "data/languages.json"] {
        std::fs::write(dir.join(disk_name(name)), &all[name]).unwrap();
    }
    std::fs::write(&folder.manifest_path, r#"{"layout": 3}"#).unwrap();
    let old = ProjectFolder::open(&folder.manifest_path).unwrap();
    assert!(old.load().unwrap().project == prj);
    old.save(&prj).unwrap();
    assert_eq!(ProjectFolder::open(&folder.manifest_path).unwrap().manifest.layout, KINDS_LAYOUT);
    assert!(library_files(&dir).iter().any(|f| f.starts_with("library/general/layer/")));
    assert!(ProjectFolder::open(&folder.manifest_path).unwrap().load().unwrap().project == prj);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

/// `pages` schematic pages, each with a free text and a line (a graphics file each) and, on every
/// seventh, a text that is a path function text (its texts stay in the page file).
fn drawn_project(pages: usize) -> Project {
    use crate::model::{Shape, TextItem};
    let mut prj = Project {
        pages: Vec::new(),
        ..Default::default()
    };
    prj.info.name = "Drawn".into();
    for n in 0..pages {
        let id = prj.new_id();
        let mut page = Page::new(
            id,
            &(n + 1).to_string(),
            &format!("Page {n}"),
            PageKind::Schematic,
        );
        page.texts.push(TextItem {
            id: prj.new_id(),
            text: format!("Note {n}"),
            path_function: n % 7 == 0,
            ..Default::default()
        });
        page.shapes.push(Shape {
            id: prj.new_id(),
            ..Default::default()
        });
        prj.pages.push(page);
    }
    prj
}

fn graphics_files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    walk(&dir.join("pages"))
        .into_iter()
        .filter(|p| p.to_string_lossy().ends_with(".graphics.json"))
        .map(|p| (rel_path(dir, &p), std::fs::read(&p).unwrap()))
        .collect()
}

fn lazy_folder(name: &str, pages: usize) -> (PathBuf, ProjectFolder, Project) {
    let dir = temp_dir(name);
    let prj = drawn_project(pages);
    let folder = ProjectFolder::create_at(&dir.join("plant.oecproj"), &prj).unwrap();
    (dir, folder, prj)
}

#[test]
fn a_lazy_open_leaves_the_graphics_in_their_files_and_loads_them_by_page() {
    let (dir, folder, prj) = lazy_folder("lazy-open", 30);
    // The first open reads the files and writes the cache, the next one reads the cache: both are lazy alike.
    for cache in [false, true, true] {
        if !cache {
            let _ = std::fs::remove_dir_all(dir.join(".cache"));
        }
        let mut lazy = folder.load_lazy().unwrap().project;
        // Pages with a path function text keep their texts in the page file, the shapes are still in the graphics file.
        assert_eq!(lazy.unloaded_graphics(), 30);
        assert!(lazy.pages.iter().all(|pg| pg.shapes.is_empty()));
        assert!(
            lazy.pages.iter().filter(|pg| pg.texts.is_empty()).count() == 25
                && lazy.pages[0].texts.len() == 1
        );
        let id = lazy.pages[3].id;
        assert_eq!(folder.load_graphics(&mut lazy, Some(&[id])).unwrap(), 1);
        assert_eq!(lazy.unloaded_graphics(), 29);
        assert_eq!(lazy.pages[3], prj.pages[3]);
        // A page that is loaded is not read again; the rest follows.
        assert_eq!(folder.load_graphics(&mut lazy, Some(&[id])).unwrap(), 0);
        assert_eq!(folder.load_graphics(&mut lazy, None).unwrap(), 29);
        assert!(lazy == prj && lazy.unloaded_graphics() == 0);
    }
    assert!(
        folder.load().unwrap().project == prj,
        "a full load stays whole"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_save_after_a_lazy_open_keeps_the_graphics_of_the_pages_it_did_not_load() {
    let (dir, folder, prj) = lazy_folder("lazy-save", 12);
    let before = graphics_files(&dir);
    assert_eq!(before.len(), 12);
    let mut lazy = folder.load_lazy().unwrap().project;
    let shown = lazy.pages[4].id;
    folder.load_graphics(&mut lazy, Some(&[shown])).unwrap();
    // An edit of another page, of the page shown, and of the engineering of an unloaded one.
    lazy.pages[1].description = "Edited".into();
    lazy.pages[4].shapes.clear();
    lazy.pages[6].name = "Renamed".into();
    let saved = folder.save(&lazy).unwrap();
    assert_eq!(saved.foreign, 0);
    let after = graphics_files(&dir);
    let shown_file = format!("pages/{shown}.graphics.json");
    assert_eq!(after.len(), 12);
    for (name, content) in &before {
        assert_eq!(after[name] == *content, *name != shown_file, "{name}");
    }
    // The pages that were never loaded have their graphics on disk as before.
    let mut want = prj.clone();
    want.pages[1].description = "Edited".into();
    want.pages[4].shapes.clear();
    want.pages[6].name = "Renamed".into();
    assert!(folder.load().unwrap().project == want);
    // The save of one edit by changeset, from a project that was not loaded.
    let mut again = folder.load_lazy().unwrap().project;
    let old = again.clone();
    again.pages[9].description = "By commit".into();
    folder
        .commit(&crate::store::Changeset::between(Some(&old), &again).unwrap())
        .unwrap();
    want.pages[9].description = "By commit".into();
    assert!(folder.load().unwrap().project == want);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_leaves_a_lazy_project_has_its_graphics() {
    let (dir, folder, prj) = lazy_folder("lazy-leave", 6);
    let lazy = folder.load_lazy().unwrap().project;
    // An archive of the folder (and so the daily backup) carries the graphics.
    let bytes = folder
        .archive_with(&lazy, &ArchiveOptions::default(), Vec::new())
        .unwrap();
    let (unpacked, _) = ProjectFolder::unpack(&bytes, &dir.join("unpacked")).unwrap();
    assert!(unpacked.load().unwrap().project == prj);
    // A new folder cannot be written from a project that lacks them.
    let error = ProjectFolder::create_at(&dir.join("other").join("o.oecproj"), &lazy).unwrap_err();
    assert!(error.contains('6'), "{error}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn loading_graphics_is_no_change_for_the_history() {
    let (dir, folder, _) = lazy_folder("lazy-history", 6);
    let mut prj = folder.load_lazy().unwrap().project;
    let mut history = crate::history::History::new(&prj);
    assert!(
        !history.track(&prj, true),
        "an open project is the committed one"
    );
    let id = prj.pages[2].id;
    folder.load_graphics(&mut prj, Some(&[id])).unwrap();
    history.sync_graphics(&prj);
    assert!(!history.track(&prj, true) && !history.can_undo());
    // An edit of the loaded page is a step, and undoing it gives the loaded page back.
    prj.pages[2].shapes.clear();
    assert!(history.track(&prj, true));
    history.undo(&mut prj);
    assert_eq!(prj.pages[2].shapes.len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_project_of_5000_pages_loads_the_graphics_of_the_visible_page_only() {
    let (dir, folder, _) = lazy_folder("lazy-5000", 5000);
    let first = folder.load_lazy().unwrap().project;
    assert_eq!((first.pages.len(), first.unloaded_graphics()), (5000, 5000));
    // From the cache.
    let mut lazy = folder.load_lazy().unwrap().project;
    let loaded = |prj: &Project| prj.pages.len() - prj.unloaded_graphics();
    assert_eq!(loaded(&lazy), 0);
    let visible = lazy.pages[2500].id;
    assert_eq!(folder.load_graphics(&mut lazy, Some(&[visible])).unwrap(), 1);
    assert_eq!(loaded(&lazy), 1, "the counter of loaded pages");
    assert!(lazy.pages[2500].shapes.len() == 1 && lazy.pages[2501].shapes.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

fn with_embedded(prj: &mut Project) {
    use crate::model::ImageItem;
    let id = prj.new_id();
    prj.pages[2].images.push(ImageItem { id, file: Document::new("photo.png", b"png bytes"), ..Default::default() });
    prj.pages[3].document = Some(Document::new("sheet.pdf", b"%PDF-1.4 lazy"));
}

#[test]
fn a_save_after_a_lazy_open_keeps_the_pictures_and_documents_of_unloaded_pages() {
    let dir = temp_dir("lazy-embedded");
    let mut prj = drawn_project(6);
    with_embedded(&mut prj);
    let folder = ProjectFolder::create_at(&dir.join("plant.oecproj"), &prj).unwrap();
    let files = std::fs::read_dir(folder.dir().join("documents")).unwrap().count();
    assert_eq!(files, 2);
    for cache in [false, true] {
        if !cache {
            let _ = std::fs::remove_dir_all(folder.dir().join(".cache"));
        }
        let mut lazy = folder.load_lazy().unwrap().project;
        lazy.pages[1].description = "Edited".into();
        folder.save(&lazy).unwrap();
        assert_eq!(std::fs::read_dir(folder.dir().join("documents")).unwrap().count(), 2);
        assert!(folder.load().unwrap().project.pages[3].document.is_some());
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_save_refuses_drawn_content_on_a_page_whose_graphics_were_not_loaded() {
    let (dir, folder, _) = lazy_folder("lazy-refuse", 4);
    let before = graphics_files(&dir);
    let mut lazy = folder.load_lazy().unwrap().project;
    lazy.pages[1].shapes.push(crate::model::Shape { id: 99_999, ..Default::default() });
    let error = folder.save(&lazy).unwrap_err();
    assert!(error.contains("not loaded"), "{error}");
    assert_eq!(graphics_files(&dir), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_graphics_file_cannot_name_a_file_outside_documents() {
    let read = |name: &str| (name == "../secret.txt").then(|| b"secret".to_vec());
    let bytes = br#"{"document":{"name":"x.pdf","data":"file:files/../secret.txt"}}"#;
    let ok = br#"{"document":{"name":"x.pdf","data":"file:files/secret.txt"}}"#;
    let read_ok = |name: &str| (name == "secret.txt").then(|| b"secret".to_vec());
    assert!(storage::drawn(ok, &read_ok).is_ok());
    assert!(storage::drawn(bytes, &read).is_err(), "a name with a path is not read");
}

/// The demo with items of one key in two standards and a list.
fn with_standards() -> Project {
    let mut prj = with_items();
    for (standard, columns) in [("acme", 5), ("nfpa", 7)] {
        prj.standards.add_item(standard, "plot_frame", "F1", serde_json::json!({"name": "F1", "columns": columns})).unwrap();
    }
    prj.standards.set_order(&["nfpa".to_string(), "acme".to_string()]).unwrap();
    prj
}

#[test]
fn items_of_several_standards_are_files_of_their_own_and_need_the_newest_layout() {
    let dir = temp_dir("standards-folder").join("plant");
    let prj = with_standards();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    assert_eq!(folder.manifest.layout, FOLDER_LAYOUT);
    let files = library_files(&dir);
    assert!(files.iter().any(|f| f.starts_with("library/acme/plot_frame/")) && files.iter().any(|f| f.starts_with("library/nfpa/plot_frame/")), "{files:?}");
    assert!(folder.load().unwrap().project == prj);
    // The open cache, written by the first lazy open and read by the second, holds them too.
    for _ in 0..2 {
        assert!(folder.load_lazy().unwrap().project.standards == prj.standards);
    }
    assert_eq!(crate::frame::find(&folder.load().unwrap().project, "F1").columns, 7);
    // A commit writes an item and removes the file of one that is gone.
    let mut edited = prj.clone();
    edited.standards.add_item("acme", "plot_frame", "F2", serde_json::json!({"name": "F2"})).unwrap();
    edited.standards.remove_item("nfpa", "plot_frame", "F1");
    folder.commit(&crate::store::Changeset::between(Some(&prj), &edited).unwrap()).unwrap();
    let files = library_files(&dir);
    assert!(!files.iter().any(|f| f.starts_with("library/nfpa/plot_frame/")) && files.iter().filter(|f| f.starts_with("library/acme/plot_frame/")).count() == 2, "{files:?}");
    assert!(folder.load().unwrap().project == edited);
    // A list changed alone leaves the item files as they are.
    let mut listed = edited.clone();
    listed.standards.set_order(&[]).unwrap();
    folder.commit(&crate::store::Changeset::between(Some(&edited), &listed).unwrap()).unwrap();
    assert!(folder.load().unwrap().project == listed && library_files(&dir) == files);
    // A build of an older layout refuses the folder.
    std::fs::write(&folder.manifest_path, format!("{{\"layout\": {}}}", FOLDER_LAYOUT - 1)).unwrap();
    let older = ProjectFolder::open(&folder.manifest_path).unwrap();
    older.save(&listed).unwrap();
    assert_eq!(ProjectFolder::open(&folder.manifest_path).unwrap().manifest.layout, FOLDER_LAYOUT);
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

#[test]
fn the_revisions_of_one_key_are_kept_per_standard() {
    let dir = temp_dir("standards-revisions").join("plant");
    let prj = with_standards();
    let folder = ProjectFolder::create(&dir, &prj).unwrap();
    let items = folder.library_revisions().unwrap();
    for standard in ["acme", "nfpa"] {
        let item = items.iter().find(|i| i.standard == standard && i.kind == "plot_frame" && i.key == "F1").unwrap_or_else(|| panic!("{standard}"));
        assert_eq!(item.revisions.len(), 1, "{standard}: its own line only");
        assert!(item.revisions.iter().all(|r| r.standard == standard));
    }
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}
