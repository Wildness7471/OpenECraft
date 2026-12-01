use super::*;
use crate::document::Document;
use crate::model::{Page, PageKind};
use crate::sample::demo_project;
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
    std::fs::write(&manifest, format!("{{\"layout\": {}}}", storage::LAYOUT + 1)).unwrap();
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
    std::fs::write(&oecz, archive::archive(&prj, &Default::default())).unwrap();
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
