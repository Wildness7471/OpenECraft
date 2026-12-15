use super::*;
use openecraft_core::store::ProjectFolder;
use crate::testing::{session, temp_dir};

#[test]
fn tools_need_an_open_project() {
    let mut s = session();
    assert!(s.project().is_err());
    assert!(s.save(None).is_err());
    assert!(s.undo().is_err());
    assert!(!s.unsaved());
}

#[test]
fn new_project_is_unsaved_until_written() {
    let dir = temp_dir("session-save");
    let mut s = session();
    s.replace(Project::default(), None);
    assert!(s.unsaved());
    assert!(s.save(None).is_err(), "no file yet");
    let file = dir.join("a.oec");
    s.save(Some(file.to_str().unwrap())).unwrap();
    assert!(!s.unsaved());
    assert_eq!(s.path.as_deref(), Some(file.as_path()));

    s.legacy_mut().unwrap().info.name = "Changed".into();
    assert!(s.unsaved());
    s.save(None).unwrap();

    let mut other = session();
    other.open(file.to_str().unwrap()).unwrap();
    assert_eq!(other.project().unwrap().info.name, "Changed");
    assert!(!other.unsaved());
}

#[test]
fn split_projects_are_saved_in_place() {
    let dir = temp_dir("session-split");
    let mut s = session();
    s.replace(openecraft_core::sample::demo_project(), None);
    let index = dir.join("demo.oecp");
    s.save(Some(index.to_str().unwrap())).unwrap();
    assert!(!s.unsaved());
    let page = dir.join("pages").join(format!("{}.json", s.project().unwrap().pages[0].id));
    assert!(page.is_file());

    let mut other = session();
    other.open(index.to_str().unwrap()).unwrap();
    assert!(other.project().unwrap().clone().with_counter_of(s.project().unwrap()) == *s.project().unwrap());
    assert_eq!((other.path.as_deref(), other.archive.as_deref()), (Some(index.as_path()), None));
    // The command line writes changes back: only the files that changed.
    let before = std::fs::read(&page).unwrap();
    other.legacy_mut().unwrap().info.name = "Changed".into();
    other.write_back().unwrap();
    assert_eq!(std::fs::read(&page).unwrap(), before);
    assert!(std::fs::read_to_string(&index).unwrap().contains("Changed"));
    assert!(!other.unsaved());
}

#[test]
fn a_save_keeps_the_changes_another_program_made_to_a_split_project() {
    let dir = temp_dir("session-foreign");
    let index = dir.join("demo.oecp");
    let mut mine = session();
    mine.replace(openecraft_core::sample::demo_project(), None);
    mine.save(Some(index.to_str().unwrap())).unwrap();
    // A colleague's change arrives while the project is open (git pull).
    let mut theirs = session();
    theirs.open(index.to_str().unwrap()).unwrap();
    theirs.legacy_mut().unwrap().pages[1].description = "Theirs".into();
    theirs.save(None).unwrap();

    mine.legacy_mut().unwrap().pages[2].description = "Mine".into();
    mine.commit();
    mine.save(None).unwrap();
    // Both changes are in the folder and in the project.
    let pages = &mine.project().unwrap().pages;
    assert_eq!((pages[1].description.as_str(), pages[2].description.as_str()), ("Theirs", "Mine"));
    assert!(!mine.unsaved());
    // Undo takes back our change, not theirs.
    assert!(mine.can_undo());
    mine.undo().unwrap();
    let pages = &mine.project().unwrap().pages;
    assert_eq!((pages[1].description.as_str(), pages[2].description == "Mine"), ("Theirs", false));
    mine.redo().unwrap();
    assert!(!mine.unsaved());
    let mut check = session();
    check.open(index.to_str().unwrap()).unwrap();
    assert!(check.project().unwrap().clone().with_counter_of(mine.project().unwrap()) == *mine.project().unwrap());

    // The same page changed by both: nothing is overwritten.
    theirs.open(index.to_str().unwrap()).unwrap();
    theirs.legacy_mut().unwrap().pages[1].description = "Theirs again".into();
    theirs.save(None).unwrap();
    mine.legacy_mut().unwrap().pages[1].description = "Mine too".into();
    let err = mine.save(None).unwrap_err();
    assert!(err.contains("pages/"), "{err}");
    check.open(index.to_str().unwrap()).unwrap();
    assert_eq!(check.project().unwrap().pages[1].description, "Theirs again");
    // Under another name the project can still be saved.
    mine.save(Some(dir.join("mine").join("demo.oecp").to_str().unwrap())).unwrap();

    // New objects of two copies get different ids.
    let (a, b) = (mine.legacy_mut().unwrap().new_id(), theirs.legacy_mut().unwrap().new_id());
    assert_ne!(a, b);
}

#[test]
fn open_reports_unreadable_and_invalid_files() {
    let dir = temp_dir("session-open");
    let mut s = session();
    assert!(s.open(dir.join("missing.oec").to_str().unwrap()).unwrap_err().starts_with("Cannot read"));
    let bad = dir.join("bad.oec");
    std::fs::write(&bad, "not json").unwrap();
    assert!(s.open(bad.to_str().unwrap()).unwrap_err().starts_with("Not a valid project file"));
    assert!(s.open(dir.join("missing.oecp").to_str().unwrap()).unwrap_err().starts_with("Cannot read"));
}

#[test]
fn every_commit_is_one_undo_step() {
    let mut s = session();
    s.replace(Project::default(), None);
    assert!(!s.can_undo());
    s.legacy_mut().unwrap().info.name = "A".into();
    s.commit();
    s.legacy_mut().unwrap().info.name = "B".into();
    s.commit();
    assert!(s.undo().unwrap());
    assert_eq!(s.project().unwrap().info.name, "A");
    assert!(s.undo().unwrap());
    assert!(!s.undo().unwrap(), "nothing left to undo");
    assert!(s.redo().unwrap());
    assert_eq!(s.project().unwrap().info.name, "A");
}

#[test]
fn project_folders_open_and_save_through_their_manifest() {
    let dir = temp_dir("session-oecproj");
    let mut s = session();
    s.replace(openecraft_core::sample::demo_project(), None);
    ProjectFolder::create(&dir.join("plant"), s.project().unwrap()).unwrap();
    let file = std::fs::read_dir(dir.join("plant")).unwrap().flatten().map(|e| e.path()).find(|p| layout::is_manifest(p)).unwrap();
    s.open(file.to_str().unwrap()).unwrap();
    assert!(!s.unsaved());
    s.legacy_mut().unwrap().info.name = "Changed".into();
    s.write_back().unwrap();
    assert!(!s.unsaved());
    let mut other = session();
    other.open(file.to_str().unwrap()).unwrap();
    assert_eq!(other.project().unwrap().info.name, "Changed");
    assert!(ProjectFolder::open(&file).is_ok(), "the manifest is still a manifest");
}

#[test]
fn saving_to_a_new_manifest_makes_a_project_folder() {
    let dir = temp_dir("session-new-oecproj");
    let mut s = session();
    s.replace(openecraft_core::sample::demo_project(), None);
    let path = s.save(Some(dir.join("plant.oecproj").to_str().unwrap())).unwrap();
    assert!(path.is_file() && dir.join("project.json").is_file() && dir.join("pages").is_dir());
    assert!(!s.unsaved());
    let mut other = session();
    other.open(path.to_str().unwrap()).unwrap();
    assert_eq!(other.project().unwrap().pages.len(), s.project().unwrap().pages.len());
}

#[test]
fn edit_commits_one_named_undo_step() {
    let mut s = session();
    s.replace(Project::default(), None);
    s.edit("rename_project", |p| p.info.name = "Renamed".into()).unwrap();
    assert_eq!(s.project().unwrap().info.name, "Renamed");
    assert!(s.can_undo());
    s.undo().unwrap();
    assert_eq!(s.project().unwrap().info.name, Project::default().info.name);
}

#[test]
fn a_project_folder_takes_every_command_without_a_save() {
    let dir = temp_dir("session-per-operation");
    let mut s = session();
    s.replace(openecraft_core::sample::demo_project(), None);
    ProjectFolder::create(&dir.join("plant"), s.project().unwrap()).unwrap();
    let file = std::fs::read_dir(dir.join("plant")).unwrap().flatten().map(|e| e.path()).find(|p| layout::is_manifest(p)).unwrap();
    s.open(file.to_str().unwrap()).unwrap();
    let name = |file: &Path| {
        let mut other = session();
        other.open(file.to_str().unwrap()).unwrap();
        other.project().unwrap().info.name.clone()
    };
    s.legacy_mut().unwrap().info.name = "Changed".into();
    s.commit();
    assert!(!s.unsaved(), "written by the commit, no save_project");
    assert_eq!(name(&file), "Changed");
    assert!(s.undo().unwrap());
    assert!(!s.unsaved());
    assert_ne!(name(&file), "Changed", "undo writes the inverse change");
    assert!(s.redo().unwrap());
    assert_eq!(name(&file), "Changed");
}

#[test]
fn a_file_project_stays_unsaved_after_a_commit() {
    let dir = temp_dir("session-per-operation-file");
    let mut s = session();
    s.replace(Project::default(), None);
    let file = dir.join("a.oec");
    s.save(Some(file.to_str().unwrap())).unwrap();
    s.legacy_mut().unwrap().info.name = "Changed".into();
    s.commit();
    assert!(s.unsaved());
}

#[test]
fn a_project_of_a_newer_format_is_never_saved() {
    let dir = temp_dir("session-newer");
    let newer = openecraft_core::model::FORMAT + 1;
    let mut value: serde_json::Value = serde_json::from_str(&Project::default().to_json()).unwrap();
    value["format"] = serde_json::json!(newer);
    let file = dir.join("newer.oec");
    let text = value.to_string();
    std::fs::write(&file, &text).unwrap();
    let mut s = session();
    assert!(s.open(file.to_str().unwrap()).unwrap().newer());
    s.legacy_mut().unwrap().info.name = "Changed".into();
    for path in [None, Some(dir.join("copy.oec"))] {
        let err = s.save(path.as_deref().and_then(|p| p.to_str())).unwrap_err();
        assert!(err.contains("newer version"), "{err}");
    }
    assert!(s.write_back().unwrap_err().contains("newer version"));
    assert!(!dir.join("copy.oec").exists());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
    // The MCP and command line tool refuses too.
    let err = crate::testing::run(&mut s, "save_project", serde_json::json!({ "path": dir.join("tool.oec").display().to_string() })).unwrap_err();
    assert!(err.contains("newer version") && !dir.join("tool.oec").exists(), "{err}");
    // Another project lifts the refusal.
    s.replace(Project::default(), None);
    s.save(Some(dir.join("fresh.oec").to_str().unwrap())).unwrap();
}

#[test]
fn analysis_after_edits_equals_a_fresh_one() {
    use crate::testing::{new_session, run};
    use openecraft_core::analysis::{Analysis, Issue};
    let messages = |v: &[Issue]| v.iter().map(|i| i.message()).collect::<Vec<_>>();
    let mut s = new_session();
    for (i, tag) in ["-K1", "-K2", "-K3"].iter().enumerate() {
        run(&mut s, "place_symbol", serde_json::json!({ "page": "1", "symbol": "coil", "x": 100 + 40 * i, "y": 100, "tag": tag })).unwrap();
        let kept = s.checked().unwrap();
        let an = Analysis::build(s.project().unwrap());
        let mut fresh = s.plugins.check(s.project().unwrap(), &an);
        fresh.sort_by_key(|i| i.severity);
        assert_eq!(messages(&kept.issues), messages(&fresh), "issues after {tag}");
        assert_eq!((kept.connections.len(), kept.wiring.len()), (an.connections.len(), an.wiring.len()));
    }
    run(&mut s, "undo", serde_json::json!({})).unwrap();
    assert_eq!(s.checked().unwrap().connections.len(), Analysis::build(s.project().unwrap()).connections.len());
}

#[test]
fn a_project_folder_opens_without_its_graphics_and_a_tool_loads_the_pages_it_names() {
    use crate::testing::run;
    use openecraft_core::model::{Page, PageKind, Shape};
    let dir = temp_dir("session-on-demand");
    let mut prj = Project { pages: Vec::new(), ..Default::default() };
    for n in 0..8 {
        let id = prj.new_id();
        let mut page = Page::new(id, &(n + 1).to_string(), &format!("Page {n}"), PageKind::Schematic);
        page.shapes.push(Shape { id: prj.new_id(), ..Default::default() });
        prj.pages.push(page);
    }
    ProjectFolder::create(&dir.join("plant"), &prj).unwrap();
    let file = std::fs::read_dir(dir.join("plant")).unwrap().flatten().map(|e| e.path()).find(|p| layout::is_manifest(p)).unwrap();
    let graphics = || -> Vec<Vec<u8>> {
        let mut files: Vec<_> = std::fs::read_dir(dir.join("plant").join("pages")).unwrap().flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(".graphics.json")).collect();
        files.sort();
        files.iter().map(|p| std::fs::read(p).unwrap()).collect()
    };
    let before = graphics();
    assert_eq!(before.len(), 8);
    let mut s = session();
    s.open(file.to_str().unwrap()).unwrap();
    assert_eq!(s.project().unwrap().unloaded_graphics(), 8);
    // An edit of a page loads that page first: no "unloaded page given new graphics" error, and the others stay in their files.
    run(&mut s, "add_text", serde_json::json!({ "page": "3", "x": 10, "y": 10, "text": "Hello" })).unwrap();
    assert_eq!(s.project().unwrap().unloaded_graphics(), 7);
    assert!(!s.unsaved());
    let after = graphics();
    assert_eq!(after.iter().zip(&before).filter(|(a, b)| a != b).count(), 1);
    // A tool that names no page reads them all.
    run(&mut s, "list_pages", serde_json::json!({})).unwrap();
    assert_eq!(s.project().unwrap().unloaded_graphics(), 0);
    s.undo().unwrap();
    assert!(s.project().unwrap().pages[2].texts.is_empty(), "undone");
    let mut other = session();
    other.open(file.to_str().unwrap()).unwrap();
    other.load_graphics(None).unwrap();
    assert!(other.project().unwrap().pages[3].texts.is_empty() && other.project().unwrap().pages[3].shapes.len() == 1);
}
