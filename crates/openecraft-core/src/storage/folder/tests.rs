use super::*;
use crate::storage::{group, INDEX};
use crate::document::Document;
use crate::model::{Page, PageKind};
use crate::sample::demo_project;

/// Empty directory for the files of one test.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openecraft-core-{}-{name}", std::process::id()));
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

#[test]
fn index_files_are_known_by_their_extension() {
    assert!(is_index(Path::new("plant/plant.oecp")));
    assert!(is_index(Path::new("PLANT.OECP")));
    assert!(!is_index(Path::new("plant.oec")));
    assert!(!is_index(Path::new("plant.oecz")));
    assert!(!is_index(Path::new("oecp")));
}

#[test]
fn projects_round_trip_through_a_folder() {
    let dir = temp_dir("folder-round-trip");
    let index = dir.join("plant").join("Plant.oecp");
    let prj = with_document();
    let written = save(&index, &prj).unwrap();
    assert_eq!(written, split(&prj).unwrap().len());
    assert!(dir.join("plant/pages").join(format!("{}.json", prj.pages[0].id)).is_file());
    assert!(dir.join("plant/data/layout.json").is_file());
    assert_eq!(std::fs::read_dir(dir.join("plant/files")).unwrap().count(), 1);

    let (back, conv) = open(&index).unwrap();
    assert!(back == prj);
    assert!(!conv.converted());
    assert!(read(&index).unwrap() == split(&prj).unwrap());
    // Saving the same project changes no file.
    assert_eq!(save(&index, &back).unwrap(), 0);
    // Git is told to leave the files as they are; a file of the user stays.
    let attributes = dir.join("plant").join(".gitattributes");
    assert!(std::fs::read_to_string(&attributes).unwrap().contains("*.oecp -text merge=openecraft"));
    std::fs::write(&attributes, "# mine\n").unwrap();
    save(&index, &back).unwrap();
    assert_eq!(std::fs::read_to_string(&attributes).unwrap(), "# mine\n");
    assert!(list(&index).unwrap().1.is_empty() && !dir.join("plant").join(JOURNAL).exists());
}

#[test]
fn saving_writes_only_what_changed_and_removes_what_is_gone() {
    let dir = temp_dir("folder-changes");
    let index = dir.join("p.oecp");
    let mut prj = with_document();
    save(&index, &prj).unwrap();
    // Files of others in the folder stay.
    let own = [dir.join("README.md"), dir.join("pages/.gitattributes"), dir.join("files/notes.txt"), dir.join("data/devices/readme.txt")];
    for path in &own {
        std::fs::write(path, "mine").unwrap();
    }
    // Left behind by a crash.
    let tmp = dir.join("pages/1.json.tmp");
    std::fs::write(&tmp, "{").unwrap();

    // One page changed: its file and nothing else.
    prj.pages[0].description = "Changed".into();
    assert_eq!(save(&index, &prj).unwrap(), 1);
    assert!(!tmp.exists());

    // The document page removed: its file and the embedded file go, the index changes.
    let page = prj.pages.pop().unwrap();
    assert_eq!(save(&index, &prj).unwrap(), 4);
    assert!(!dir.join("pages").join(format!("{}.json", page.id)).exists());
    assert!(!dir.join("files").read_dir().unwrap().flatten().any(|e| e.file_name().to_string_lossy().ends_with(".pdf")));
    // No device left: the folder goes too, unless it holds files of others.
    prj.devices.clear();
    prj.strips.clear();
    save(&index, &prj).unwrap();
    assert!(dir.join("data/devices/readme.txt").is_file());
    assert_eq!(dir.join("data/devices").read_dir().unwrap().count(), 1);
    assert!(!dir.join("data/strips").exists());
    for path in &own {
        assert_eq!(std::fs::read_to_string(path).unwrap(), "mine");
    }
    assert!(open(&index).unwrap().0.with_counter_of(&prj) == prj);
}

#[test]
fn a_copy_without_a_settings_folder_takes_a_number_of_its_own() {
    let dir = temp_dir("folder-ids");
    let index = dir.join("p.oecp");
    let prj = demo_project();
    save(&index, &prj).unwrap();
    // Reading does not change how ids are given: the comparison, a template or the
    // project database read projects too.
    let (mut read, _) = open(&index).unwrap();
    assert_eq!(read.new_id(), prj.next_id);
    assert!(crate::project_templates::from_template(&open(&index).unwrap().0, "New", "").claim.place.is_none());
    // Opened to be edited, a copy takes a number of its own: its ids are apart from those in use.
    let (mut a, _) = open(&index).unwrap();
    a.claim_client(None);
    assert!(a.claim.client != 0 && a.claim.place.is_some());
    let (first, again) = (a.new_id(), a.claim_client(None));
    assert!(again.is_none() && crate::objectid::client_of(first) == a.claim.client && a.new_id() == first + 1);
    assert!(!prj.object_ids().contains(&first));
    assert!(!a.to_json().contains("claim"));
    // The number stays through undo (a clone taken before).
    let before = a.clone();
    let id = a.new_id();
    a = before;
    assert_eq!(a.new_id(), id);
    // A project file counts on, and so does a subproject: its ids are reserved.
    let mut file = Project::from_json(&prj.to_json()).unwrap();
    assert_eq!(file.new_id(), prj.next_id);
    let mut sub = prj.clone();
    sub.subprojects.parent = Some(Default::default());
    sub.claim_client(None);
    assert_eq!(sub.new_id(), prj.next_id);
}

/// Changes a file as another program would (also its time, whatever the clock does).
fn change(path: &Path, content: &[u8]) {
    std::fs::write(path, content).unwrap();
    let later = SystemTime::now() + std::time::Duration::from_secs(5);
    std::fs::File::options().write(true).open(path).unwrap().set_modified(later).unwrap();
}

#[test]
fn a_save_keeps_what_another_program_changed() {
    let dir = temp_dir("folder-tracked");
    let index = dir.join("p.oecp");
    let base = with_document();
    let mut tracked = None;
    assert_eq!(save_tracked(&index, &base, &mut tracked).unwrap(), Saved { changed: split(&base).unwrap().len(), foreign: 0 });
    // Nothing changed: nothing is written, and nothing is read but the folder.
    assert_eq!(save_tracked(&index, &base, &mut tracked).unwrap(), Saved::default());

    // A colleague's changes arrive (git pull) while the project is open: a page
    // changed, a page added with its place in the index, a device removed.
    let mut theirs = base.clone();
    theirs.pages[2].description = "Theirs".into();
    let id = theirs.next_id + 5000;
    theirs.pages.push(Page::new(id, "90", "Theirs", PageKind::Schematic));
    theirs.next_id = id + 1;
    let gone = theirs.devices.keys().next().unwrap().clone();
    theirs.devices.remove(&gone);
    let files = split(&theirs).unwrap();
    let page = |p: &Project, i: usize| format!("pages/{}.json", p.pages[i].id);
    for name in [page(&theirs, 2), format!("pages/{id}.json")] {
        change(&dir.join(&name), &files[&name]);
    }
    change(&index, &files[INDEX]);
    let device = list(&index).unwrap().0.into_iter().find(|file| file.name.starts_with("data/devices/") && !files.contains_key(&file.name)).unwrap();
    std::fs::remove_file(&device.path).unwrap();

    // We changed another page and removed the document page with its file.
    let mut ours = base.clone();
    ours.pages[1].description = "Ours".into();
    let removed = ours.pages.pop().unwrap();
    let saved = save_tracked(&index, &ours, &mut tracked);
    // The index was changed by both (their page, our removed page): nothing is written.
    let err = saved.unwrap_err();
    assert!(err.contains("p.oecp") || err.contains(INDEX), "{err}");
    assert!(dir.join(format!("pages/{}.json", removed.id)).exists());
    assert!(!String::from_utf8(std::fs::read(dir.join(page(&ours, 1))).unwrap()).unwrap().contains("Ours"));

    // Without the change both made to the index, our changes are written next to theirs.
    let mut ours = base.clone();
    ours.pages[1].description = "Ours".into();
    let saved = save_tracked(&index, &ours, &mut tracked).unwrap();
    assert_eq!(saved, Saved { changed: 1, foreign: 4 });
    let (merged, _) = open(&index).unwrap();
    assert_eq!((merged.pages[1].description.as_str(), merged.pages[2].description.as_str()), ("Ours", "Theirs"));
    assert_eq!(merged.pages.len(), base.pages.len() + 1);
    assert!(!merged.devices.contains_key(&gone));
    // Saving again still leaves their files alone, until the project is read again.
    ours.pages[0].description = "More".into();
    assert_eq!(save_tracked(&index, &ours, &mut tracked).unwrap(), Saved { changed: 1, foreign: 4 });
    assert_eq!(open(&index).unwrap().0.pages.len(), base.pages.len() + 1);
    let mut tracked = Some(track(&index).unwrap());
    let (merged, _) = open(&index).unwrap();
    assert_eq!(save_tracked(&index, &merged, &mut tracked).unwrap(), Saved::default());

    // An embedded file we no longer use stays while files of others are unknown: a
    // page of theirs may use it. Alone we remove it.
    let mut tracked = Some(track(&index).unwrap());
    let mut alone = merged.clone();
    let doc = alone.pages.iter().position(|p| p.document.is_some()).unwrap();
    alone.pages.remove(doc);
    change(&dir.join(page(&merged, 3)), &{
        let mut p = merged.clone();
        p.pages[3].description = "Again".into();
        split(&p).unwrap()[&page(&merged, 3)].clone()
    });
    assert_eq!(save_tracked(&index, &alone, &mut tracked).unwrap().foreign, 1);
    assert_eq!(dir.join("files").read_dir().unwrap().count(), 1);
    let mut tracked = Some(track(&index).unwrap());
    let (now, _) = open(&index).unwrap();
    let mut alone = now.clone();
    alone.info.name = "Alone".into();
    assert_eq!(save_tracked(&index, &alone, &mut tracked).unwrap(), Saved { changed: 2, foreign: 0 });
    assert!(!dir.join("files").exists());

    // Another place is written as a whole.
    let other = dir.join("copy").join("p.oecp");
    assert_eq!(save_tracked(&other, &alone, &mut tracked).unwrap().changed, split(&alone).unwrap().len());
    assert!(open(&other).unwrap().0 == alone);
}

#[test]
fn a_save_stopped_by_a_crash_is_finished_or_never_happened() {
    let dir = temp_dir("folder-journal");
    let index = dir.join("p.oecp");
    let old = with_document();
    save(&index, &old).unwrap();
    let mut new = old.clone();
    new.pages[0].description = "New".into();
    new.info.name = "New".into();
    let removed = new.pages.pop().unwrap();
    let (was, wanted) = (split(&old).unwrap(), split(&new).unwrap());
    let changed: Vec<&String> = wanted.iter().filter(|(name, content)| was.get(*name) != Some(*content)).map(|(name, _)| name).collect();
    let gone: Vec<String> = was.keys().filter(|name| !wanted.contains_key(*name)).cloned().collect();
    assert!(changed.len() >= 2 && gone.len() == 3, "{changed:?} {gone:?}");
    let stage = || {
        for name in &changed {
            std::fs::write(tmp_path(&file_path(&dir, &index, name)), &wanted[*name]).unwrap();
        }
    };

    // Stopped while the files were written: the project is as it was.
    stage();
    assert!(open(&index).unwrap().0 == old);
    // The next save clears what was left.
    assert_eq!(save(&index, &old).unwrap(), 0);
    assert!(list(&index).unwrap().1.is_empty());

    // Stopped after the journal: the save is finished by the next access, also
    // when some files had taken their places already.
    stage();
    let journal = Journal { index: "p.oecp".into(), new: false, write: changed.iter().map(|name| name.to_string()).collect(), remove: gone.clone() };
    std::fs::write(dir.join(JOURNAL), serde_json::to_vec(&journal).unwrap()).unwrap();
    let first = file_path(&dir, &index, changed[0]);
    std::fs::rename(tmp_path(&first), &first).unwrap();
    assert!(open(&index).unwrap().0.with_counter_of(&new) == new);
    assert!(!dir.join(JOURNAL).exists() && list(&index).unwrap().1.is_empty());
    assert!(!dir.join(format!("pages/{}.json", removed.id)).exists());
    assert!(read(&index).unwrap() == wanted);
    // A journal that cannot be read is dropped.
    std::fs::write(dir.join(JOURNAL), "{").unwrap();
    assert!(open(&index).unwrap().0.with_counter_of(&new) == new);
    assert!(!dir.join(JOURNAL).exists());
}

#[test]
fn a_tracked_save_serializes_only_what_changed() {
    let dir = temp_dir("folder-incremental");
    let index = dir.join("p.oecp");
    let mut prj = with_document();
    let mut tracked = None;
    save_tracked(&index, &prj, &mut tracked).unwrap();
    assert!(tracked.as_ref().unwrap().last.as_ref() == Some(&prj));
    // A project that was read may differ from its files: its first save compares all.
    let (opened, _, read) = open_tracked(&index).unwrap();
    assert!(read.last.is_none() && read.files == tracked.as_ref().unwrap().files);
    let mut tracked = Some(read);
    assert_eq!(save_tracked(&index, &opened, &mut tracked).unwrap(), Saved::default());
    assert!(tracked.as_ref().unwrap().last.is_some());

    // Later saves look at what differs from the project saved before.
    prj.pages[1].description = "Changed".into();
    let tag = prj.devices.keys().next().unwrap().clone();
    prj.devices.get_mut(&tag).unwrap().description = "Changed".into();
    assert_eq!(save_tracked(&index, &prj, &mut tracked).unwrap().changed, 2);
    let id = prj.new_id();
    prj.pages.push(Page::new(id, "9", "New", PageKind::Schematic));
    // The page and the order of the pages in the index.
    assert_eq!(save_tracked(&index, &prj, &mut tracked).unwrap().changed, 2);
    // A removed page goes; its embedded file stays until the project is saved as a
    // whole (other pages that were not looked at may use it).
    let doc = prj.pages.iter().position(|p| p.document.is_some()).unwrap();
    prj.pages.remove(doc);
    assert_eq!(save_tracked(&index, &prj, &mut tracked).unwrap().changed, 3);
    assert_eq!(dir.join("files").read_dir().unwrap().count(), 1);
    assert!(open(&index).unwrap().0.with_counter_of(&prj) == prj);
    let (opened, _, read) = open_tracked(&index).unwrap();
    assert_eq!(save_tracked(&index, &opened, &mut Some(read)).unwrap().changed, 1);
    assert!(!dir.join("files").exists());
    assert!(open(&index).unwrap().0.with_counter_of(&prj) == prj);
}

#[test]
fn an_embedded_file_added_after_a_tracked_save_is_written() {
    // Regression: with a project saved before, every embedded file counted as left
    // out, so a new one was never written and the project could not be opened.
    let dir = temp_dir("folder-new-embedded");
    let index = dir.join("p.oecp");
    let mut prj = demo_project();
    let mut tracked = None;
    save_tracked(&index, &prj, &mut tracked).unwrap();
    let id = prj.new_id();
    let mut doc = Page::new(id, "8", "Data sheet", PageKind::Document);
    doc.document = Some(Document::new("sheet.pdf", b"%PDF-1.4 added later"));
    prj.pages.push(doc);
    // The page and its graphics file, the embedded file and the index.
    assert_eq!(save_tracked(&index, &prj, &mut tracked).unwrap().changed, 4);
    assert_eq!(dir.join("files").read_dir().unwrap().count(), 1);
    let (back, _) = open(&index).unwrap();
    assert!(back == prj);
    assert_eq!(back.pages.last().unwrap().document.as_ref().unwrap().bytes().unwrap(), b"%PDF-1.4 added later");
    // An image on a page that was already saved, and a second use of the same file.
    let (first, second) = (prj.new_id(), prj.new_id());
    prj.pages[0].images.push(crate::model::ImageItem { id: first, file: Document::new("photo.png", b"png bytes"), ..Default::default() });
    prj.pages[1].images.push(crate::model::ImageItem { id: second, file: Document::new("copy.pdf", b"%PDF-1.4 added later"), ..Default::default() });
    save_tracked(&index, &prj, &mut tracked).unwrap();
    assert_eq!(dir.join("files").read_dir().unwrap().count(), 2);
    assert!(open(&index).unwrap().0.with_counter_of(&prj) == prj);
}

#[test]
fn files_of_no_project_are_neither_replaced_nor_removed() {
    let dir = temp_dir("folder-not-free");
    // A folder someone keeps other JSON files in.
    for name in ["data/measurements/a.json", "data/config.json", "pages/notes.json"] {
        std::fs::create_dir_all(dir.join(name).parent().unwrap()).unwrap();
        std::fs::write(dir.join(name), "mine").unwrap();
    }
    let index = dir.join("plant.oecp");
    for result in [save(&index, &demo_project()).map(|_| ()), save_tracked(&index, &demo_project(), &mut None).map(|_| ())] {
        let err = result.unwrap_err();
        assert!(err.contains("belong to no project"), "{err}");
    }
    assert!(!index.exists());
    for name in ["data/measurements/a.json", "data/config.json", "pages/notes.json"] {
        assert_eq!(std::fs::read_to_string(dir.join(name)).unwrap(), "mine");
    }
    // Files of other kinds do not make a folder someone else's.
    let dir = temp_dir("folder-free");
    std::fs::create_dir_all(dir.join("data")).unwrap();
    std::fs::write(dir.join("data/readme.txt"), "mine").unwrap();
    std::fs::write(dir.join("notes.json"), "mine").unwrap();
    save(&dir.join("plant.oecp"), &demo_project()).unwrap();
    assert_eq!(std::fs::read_to_string(dir.join("notes.json")).unwrap(), "mine");

    // A first save that was stopped before its index is finished by the next one.
    let dir = temp_dir("folder-first-save");
    let index = dir.join("plant.oecp");
    let prj = demo_project();
    let files = split(&prj).unwrap();
    let page = files.keys().find(|name| name.starts_with("pages/")).unwrap();
    std::fs::create_dir_all(dir.join("pages")).unwrap();
    std::fs::write(dir.join(page), &files[page]).unwrap();
    std::fs::write(dir.join("pages/999999.json"), "{}").unwrap();
    std::fs::write(dir.join(JOURNAL), serde_json::to_vec(&Journal { index: "plant.oecp".into(), new: true, ..Default::default() }).unwrap()).unwrap();
    assert!(open(&index).is_err(), "no project yet");
    assert!(dir.join(JOURNAL).exists());
    save(&index, &prj).unwrap();
    assert!(open(&index).unwrap().0.with_counter_of(&prj) == prj);
    assert!(!dir.join(JOURNAL).exists() && !dir.join("pages/999999.json").exists());
}

#[test]
fn a_journal_touches_only_the_files_of_the_project() {
    let dir = temp_dir("folder-journal-paths");
    let project = dir.join("repo").join("plant");
    let index = project.join("p.oecp");
    let prj = demo_project();
    save(&index, &prj).unwrap();
    // Files outside the project, and one inside that is not a file of the format.
    let outside = dir.join("secret.json");
    let sibling = dir.join("repo").join("other.json");
    let inside = project.join("README.md");
    for path in [&outside, &sibling, &inside] {
        std::fs::write(path, "keep").unwrap();
    }
    let page = format!("pages/{}.json", prj.pages[0].id);
    let absolute = outside.display().to_string();
    let bad: Vec<Journal> = vec![
        Journal { index: "p.oecp".into(), remove: vec!["../../secret.json".into()], ..Default::default() },
        Journal { index: "p.oecp".into(), remove: vec!["pages/../../other.json".into()], ..Default::default() },
        Journal { index: "p.oecp".into(), remove: vec![absolute.clone()], ..Default::default() },
        Journal { index: "p.oecp".into(), remove: vec!["README.md".into()], ..Default::default() },
        Journal { index: "p.oecp".into(), write: vec!["data/../../other.json".into()], ..Default::default() },
        // A good name does not carry a bad one, and the index is a file of this folder.
        Journal { index: "p.oecp".into(), remove: vec![page.clone(), "../other.json".into()], ..Default::default() },
        Journal { index: "../other.oecp".into(), remove: vec![page.clone()], ..Default::default() },
        Journal { index: "README.md".into(), remove: vec![page.clone()], ..Default::default() },
    ];
    for journal in bad {
        std::fs::write(project.join(JOURNAL), serde_json::to_vec(&journal).unwrap()).unwrap();
        std::fs::write(tmp_path(&sibling), "replaced").unwrap();
        assert!(open(&index).unwrap().0 == prj, "{:?} {:?}", journal.write, journal.remove);
        assert!(!project.join(JOURNAL).exists(), "the journal is dropped");
        for path in [&outside, &sibling, &inside] {
            assert_eq!(std::fs::read_to_string(path).unwrap(), "keep");
        }
    }
    for (name, good) in [("p.oecp", false), (INDEX, true), (page.as_str(), true), ("data/devices/a/x.json", true), ("files/x.pdf", false), ("pages/a\\b.json", false), ("C:/x/pages/1.json", false), ("/pages/1.json", false), ("pages//1.json", false)] {
        assert_eq!(confined(name), good, "{name}");
    }
    // Git is told to leave the journal and the temporary files out.
    let ignore = std::fs::read_to_string(project.join(".gitignore")).unwrap();
    assert!(ignore.contains(".oecp-save") && ignore.contains("*.tmp"));
}

#[test]
fn the_files_as_they_were_read_can_be_stored_with_a_session() {
    let dir = temp_dir("folder-stored");
    let index = dir.join("p.oecp");
    let base = demo_project();
    save(&index, &base).unwrap();
    // The editor is closed with the project open ...
    let (mut restored, _, read) = open_tracked(&index).unwrap();
    let stored = serde_json::to_string(&read).unwrap();
    assert!(!stored.contains("\"last\"") && !stored.contains("\"foreign\""));
    restored.pages[0].description = "Unsaved".into();
    // ... a pull changes the folder meanwhile ...
    let mut theirs = base.clone();
    theirs.pages[1].description = "Pulled".into();
    let name = format!("pages/{}.json", theirs.pages[1].id);
    change(&dir.join(&name), &split(&theirs).unwrap()[&name]);
    // ... and the next run saves the restored project: the pulled page stays.
    let mut tracked: Option<Tracked> = Some(serde_json::from_str(&stored).unwrap());
    assert!(tracked.as_ref().unwrap().is_for(&index) && tracked.as_ref().unwrap().files == read.files);
    let saved = save_tracked(&index, &restored, &mut tracked).unwrap();
    assert_eq!(saved, Saved { changed: 1, foreign: 1 });
    assert_eq!(tracked.as_ref().unwrap().foreign().iter().collect::<Vec<_>>(), [&name]);
    let (merged, _) = open(&index).unwrap();
    assert_eq!((merged.pages[0].description.as_str(), merged.pages[1].description.as_str()), ("Unsaved", "Pulled"));
    assert!(crate::storage::take_over(&restored, &merged, tracked.as_ref().unwrap().foreign()) == merged);

    // Without the stamps nothing is known: a file that differs is not overwritten.
    let mut stale = base.clone();
    stale.pages[2].description = "Stale".into();
    let mut unknown = Some(Tracked::unknown(&index));
    let err = save_tracked(&index, &stale, &mut unknown).unwrap_err();
    assert!(err.contains("pages/"), "{err}");
    assert!(open(&index).unwrap().0 == merged);
    // A project that is the same as its files saves, and is known from then on.
    let mut unknown = Some(Tracked::unknown(&index));
    assert_eq!(save_tracked(&index, &merged, &mut unknown).unwrap(), Saved::default());
    let mut next = merged.clone();
    next.pages[2].description = "Next".into();
    assert_eq!(save_tracked(&index, &next, &mut unknown).unwrap(), Saved { changed: 1, foreign: 0 });
}

#[test]
fn a_folder_holds_one_project() {
    let dir = temp_dir("folder-one");
    save(&dir.join("a.oecp"), &demo_project()).unwrap();
    let err = save(&dir.join("b.oecp"), &demo_project()).unwrap_err();
    assert!(err.contains("a.oecp"), "{err}");
    assert!(!dir.join("b.oecp").exists());
    save(&dir.join("a.oecp"), &Project::default()).unwrap();
}

#[test]
fn a_project_saved_among_other_files_gets_a_folder_of_its_own() {
    let dir = temp_dir("folder-place");
    // An empty or new folder is taken as it is.
    assert_eq!(place(&dir.join("plant.oecp")), dir.join("plant.oecp"));
    assert_eq!(place(&dir.join("new").join("plant.oecp")), dir.join("new").join("plant.oecp"));
    assert_eq!(place(&dir.join("plant.v2")), dir.join("plant.v2.oecp"));
    // So is the folder of the project itself.
    save(&dir.join("plant.oecp"), &demo_project()).unwrap();
    assert_eq!(place(&dir.join("plant.oecp")), dir.join("plant.oecp"));
    // Next to other files the project goes into a folder named like it.
    assert_eq!(place(&dir.join("other.oecp")), dir.join("other").join("other.oecp"));
    assert_eq!(place(&dir.join("other")), dir.join("other").join("other.oecp"));
}

#[test]
fn missing_and_broken_folders_are_reported() {
    let dir = temp_dir("folder-broken");
    assert!(open(&dir.join("none.oecp")).unwrap_err().contains("none.oecp"));
    let index = dir.join("p.oecp");
    let prj = demo_project();
    save(&index, &prj).unwrap();
    let page = dir.join("pages").join(format!("{}.json", prj.pages[0].id));
    std::fs::remove_file(&page).unwrap();
    assert!(open(&index).unwrap_err().contains(&format!("pages/{}.json", prj.pages[0].id)));
}

/// The reference project of the speed budgets (`sample::bench_project`) plus `devices` synthetic devices and library items,
/// every device with [`PROPERTIES`] properties.
fn large_project(pages: usize, devices: usize) -> Project {
    let mut prj = crate::sample::bench_project(pages, 1);
    let device = prj.devices.iter().next().unwrap().1.clone();
    for i in 0..devices {
        prj.devices.insert(format!("=A{}+S{}-K{i}", i % 40, i % 7), device.clone());
    }
    for (i, device) in prj.devices.values_mut().enumerate() {
        device.values.extend((0..PROPERTIES).map(|k| (format!("bench.property_{k:02}"), format!("value {i}-{k}"))));
    }
    // Library items, a file each in `library/`: a title block for every 20 pages.
    let form = crate::forms::title_block(&prj, 0).into_owned();
    prj.forms.title_blocks.extend((0..pages.div_ceil(20)).map(|i| crate::model::forms::Form { name: format!("Title block {i}"), ..form.clone() }));
    prj
}

/// Properties of each device, so that a record is as large as one of a real project (about 1 KB).
const PROPERTIES: usize = 30;

/// The project with the group size `size` for its cables and harnesses (the setting `group_sizes`).
fn with_group_size(prj: Project, size: u64) -> Project {
    let mut value = serde_json::to_value(&prj).unwrap();
    value["group_sizes"] = serde_json::json!({"cables": size, "harnesses": size});
    serde_json::from_value(value).unwrap()
}

/// One macro inserted: a page changed and ten devices added.
fn macro_edit(prj: &mut Project) {
    let at = prj.pages.len() / 2;
    prj.pages[at].description = "Macro".into();
    let device = prj.devices.iter().next().unwrap().1.clone();
    for i in 0..10 {
        prj.devices.insert(format!("=ZZ+MACRO-K{i}"), device.clone());
    }
}

/// An id for the drawn object `i` of a page that no other id of the project has (ids of these pages are not used by the benchmark's own).
fn prj_id(page: &crate::model::Page, i: usize) -> u64 {
    page.id * 1_000 + i as u64 + 1
}

fn env_usize(key: &str, default: usize) -> usize {
    std::env::var(key).ok().and_then(|v| v.replace(['_', ','], "").parse().ok()).unwrap_or(default)
}

fn ms(start: std::time::Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

fn bytes(files: &Files) -> usize {
    files.values().map(Vec::len).sum()
}

/// What the files would take on a disk with 4 KB blocks.
fn on_disk(files: &Files) -> usize {
    files.values().map(|c| c.len().div_ceil(4096).max(1) * 4096).sum()
}

fn mb(n: usize) -> String {
    format!("{:.1} MB", n as f64 / 1e6)
}

fn write_all(dir: &Path, files: &Files) {
    let all: Vec<(&String, &Vec<u8>)> = files.iter().collect();
    for r in par_map(&all, |(name, content)| {
        let at = dir.join(name);
        std::fs::create_dir_all(at.parent().unwrap()).and_then(|_| std::fs::write(&at, content))
    }) {
        r.unwrap();
    }
}

/// Reads and parses every file as JSON text (the files that are not JSON are only read).
fn read_all(dir: &Path, index: &str, files: &Files) -> usize {
    let names: Vec<&String> = files.keys().collect();
    par_map(&names, |name| {
        let content = std::fs::read(dir.join(if *name == INDEX { index } else { name })).unwrap();
        if name.ends_with(".json") || name.ends_with(".oecp") {
            serde_json::from_slice::<serde_json::Value>(&content).unwrap();
        }
        content.len()
    })
    .iter()
    .sum()
}

/// Runs git in `dir`; the time in ms, or none when git is not there or fails.
fn git(dir: &Path, args: &[&str]) -> Option<f64> {
    let start = std::time::Instant::now();
    let out = std::process::Command::new("git").arg("-C").arg(dir).args(["-c", "user.name=bench", "-c", "user.email=bench@example.com", "-c", "core.autocrlf=false"]).args(args).output().ok()?;
    out.status.success().then(|| ms(start))
}

fn cell(t: Option<f64>) -> String {
    t.map_or("n/a".into(), |t| format!("{t:.0}"))
}

/// Stable places of records in group files (throwaway prototype): a record keeps its group, a new record
/// goes into the open group of its kind, as the kind blocks of plan 3.25 do.
struct Blocks {
    size: usize,
    group: BTreeMap<String, usize>,
    open: BTreeMap<String, (usize, usize)>,
}

impl Blocks {
    fn place(&mut self, dir: &str, path: &str) -> usize {
        if let Some(g) = self.group.get(path) {
            return *g;
        }
        let open = self.open.entry(dir.to_string()).or_insert((0, 0));
        if open.1 == self.size {
            *open = (open.0 + 1, 0);
        }
        open.1 += 1;
        self.group.insert(path.to_string(), open.0);
        open.0
    }
}

/// Throwaway prototype of the planned line format: every file pretty printed (one property per line,
/// keys in a fixed order: sorted), and the record files of `data/<kind>/` collected in group files of
/// `blocks.size` records. Points are not kept inline here, so the sizes are a little too large.
fn grouped(files: &Files, blocks: &mut Blocks) -> Files {
    let pretty = |value: &serde_json::Value| serde_json::to_vec_pretty(value).unwrap();
    let mut out = Files::new();
    let mut groups: BTreeMap<String, serde_json::Map<String, serde_json::Value>> = BTreeMap::new();
    for (name, content) in files {
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(content) else {
            out.insert(name.clone(), content.clone());
            continue;
        };
        match name.strip_prefix("data/").and_then(|rest| rest.split_once('/')) {
            Some((kind, record)) if blocks.size > 1 && record.ends_with(".json") && record.contains('/') => {
                let dir = format!("data/{kind}");
                let at = format!("{dir}/g{:05}.json", blocks.place(&dir, name));
                assert!(groups.entry(at).or_default().insert(record.trim_end_matches(".json").replace('/', "_"), value).is_none(), "{name}");
            }
            _ => {
                out.insert(name.clone(), pretty(&value));
            }
        }
    }
    for (name, records) in groups {
        out.insert(name, pretty(&serde_json::Value::Object(records)));
    }
    out
}

/// The records of the group files of `files`.
fn records_in(files: &Files) -> usize {
    files.iter().filter(|(name, _)| name.starts_with("data/") && name.rsplit('/').next().is_some_and(|f| f.starts_with('g'))).map(|(_, content)| serde_json::from_slice::<serde_json::Value>(content).unwrap().as_object().unwrap().len()).sum()
}

/// The files of a folder by their path in it, without the hidden ones (`.git`, `.session`, `.gitignore`).
fn disk_files(dir: &Path) -> Files {
    let mut out = Files::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(at) = todo.pop() {
        for entry in std::fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().unwrap().to_string_lossy().starts_with('.') {
                continue;
            }
            if path.is_dir() {
                todo.push(path);
            } else {
                out.insert(path.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/"), std::fs::read(&path).unwrap());
            }
        }
    }
    out
}

/// Measures the project folder as the editor writes it (`store::ProjectFolder`, with its library files) and the
/// prototype of group files on a project of `pages` pages and `devices` more devices
/// (`cargo test -p openecraft-core --release storage_benchmark -- --ignored --nocapture`, sizes from `OEC_PAGES`
/// and `OEC_DEVICES`); prints table rows. The opens come right after the save, so the files are in the cache of the system.
fn storage_benchmark(pages: usize, devices: usize, with_git: bool, group: Option<u64>) {
    use crate::store::{Changeset, ProjectFolder};
    let dir = temp_dir(&format!("folder-bench-{pages}-{devices}-{}", group.unwrap_or(0)));
    let mut prj = large_project(pages, devices);
    if let Some(size) = group {
        prj = with_group_size(prj, size);
    }
    // `OEC_DRAWN`: free texts and lines on every page, to see what a lazy open (3.3) leaves out.
    for page in prj.pages.iter_mut() {
        for i in 0..env_usize("OEC_DRAWN", 0) {
            let (text, shape) = (prj_id(page, 2 * i), prj_id(page, 2 * i + 1));
            page.texts.push(crate::model::TextItem { id: text, text: format!("Note {i} on page {}", page.name), ..Default::default() });
            page.shapes.push(crate::model::Shape { id: shape, ..Default::default() });
        }
    }
    println!("\n{pages} pages, {} devices, {} MB project file", prj.devices.len(), prj.to_json().len() >> 20);
    let files = split(&prj).unwrap();

    // Today: the project folder, as the editor saves and opens it.
    let manifest = dir.join("today").join("bench.oecproj");
    let t = std::time::Instant::now();
    let folder = ProjectFolder::create_at(&manifest, &prj).unwrap();
    let first = ms(t);
    // The first open of a day also writes the daily backup of the folder.
    let t = std::time::Instant::now();
    folder.load().unwrap();
    let backup = ms(t);
    // The open cache (3.27): the load above wrote it. This open comes right after the files were written, so those
    // written in the last two seconds before the cache are hashed (racily clean); it then renews their stamps, and the
    // next open reads the cache alone. What the open project keeps is the heap in use.
    let t = std::time::Instant::now();
    drop(ProjectFolder::open(&manifest).unwrap().load().unwrap());
    let racy = ms(t);
    let (before, t) = (crate::alloc_count::live(), std::time::Instant::now());
    crate::alloc_count::reset_peak();
    let opened = ProjectFolder::open(&manifest).unwrap().load().unwrap().project;
    let open = ms(t);
    let (kept, peak) = (crate::alloc_count::live() - before, crate::alloc_count::peak() - before);
    let cache = std::fs::metadata(manifest.parent().unwrap().join(".cache/open.bin")).unwrap().len();
    println!("open from the cache: {open:.0} ms, the first {racy:.0} ms ({} cache file), {} in memory, peak {} during the open", mb(cache as usize), mb(kept), mb(peak));
    // The same open without the graphics of the pages (3.3): the pages with a graphics file stay unloaded until one is shown.
    let (before, t) = (crate::alloc_count::live(), std::time::Instant::now());
    crate::alloc_count::reset_peak();
    let mut lazy = ProjectFolder::open(&manifest).unwrap().load_lazy().unwrap().project;
    let lazy_open = ms(t);
    let (lazy_kept, lazy_peak) = (crate::alloc_count::live() - before, crate::alloc_count::peak() - before);
    let unloaded = lazy.unloaded_graphics();
    let shown = lazy.pages[lazy.pages.len() / 2].id;
    ProjectFolder::open(&manifest).unwrap().load_graphics(&mut lazy, Some(&[shown])).unwrap();
    println!("lazy open: {lazy_open:.0} ms, {} in memory, peak {}; {unloaded} of {pages} pages have graphics not loaded, {} loaded after one page is shown", mb(lazy_kept), mb(lazy_peak), pages - lazy.unloaded_graphics());
    drop(lazy);
    assert!(split(&opened).unwrap() == files);
    let path = manifest.parent().unwrap();
    let disk = disk_files(path);
    let library = disk.keys().filter(|n| n.starts_with("library/")).count();
    assert!(library > 0, "no library files");
    let t = std::time::Instant::now();
    read_all(path, INDEX, &disk);
    let parse = ms(t);
    let t = std::time::Instant::now();
    assert_eq!(ProjectFolder::open(&manifest).unwrap().save(&prj).unwrap().changed, 0);
    let nothing = ms(t);
    let add = with_git.then(|| git(path, &["init", "-q"]).and_then(|_| git(path, &["add", "-A"]))).flatten();
    if add.is_some() {
        git(path, &["commit", "-q", "-m", "first"]);
    }
    let before = prj.clone();
    macro_edit(&mut prj);
    // As the editor writes an edit (`Session::flush_store`): the changes since the last write.
    let t = std::time::Instant::now();
    let set = Changeset::between(Some(&before), &prj).unwrap();
    let between = ms(t);
    let compared = set.pages.len() + set.records.len() + set.files.len();
    let changed = ProjectFolder::open(&manifest).unwrap().commit(&set).unwrap().changed;
    let edit = ms(t);
    let status = add.and(git(path, &["status", "--porcelain"]));
    let clone = add.and_then(|_| git(&dir, &["clone", "-q", "today", "cloned"]));
    println!("| project folder, cables in groups of {} | {} ({library} library) | {} / {} | {first:.0} | {backup:.0} / {open:.0} ({parse:.0}) | {nothing:.0} | {edit:.0} ({between:.0} changeset of {compared} files, {changed} written) | {} / {} / {} |", group.unwrap_or(group::SIZE), disk.len(), mb(bytes(&disk)), mb(on_disk(&disk)), cell(add), cell(status), cell(clone));
    let _ = std::fs::remove_dir_all(&dir);

    // Prototype: group files of 1, 16, 64 and 256 records.
    let before = files;
    let after = split(&prj).unwrap();
    let records = before.keys().filter(|n| n.starts_with("data/") && n.matches('/').count() >= 3).count();
    for size in group.map_or(vec![1, 16, 64, 256], |g| vec![g as usize]) {
        let mut blocks = Blocks { size, group: BTreeMap::new(), open: BTreeMap::new() };
        let old = grouped(&before, &mut blocks);
        let new = grouped(&after, &mut blocks);
        if size > 1 {
            assert_eq!(records_in(&old), records);
        }
        let folder = dir.join(format!("g{size}"));
        let t = std::time::Instant::now();
        write_all(&folder, &old);
        let first = ms(t);
        let t = std::time::Instant::now();
        read_all(&folder, INDEX, &old);
        let open = ms(t);
        let add = with_git.then(|| git(&folder, &["init", "-q"]).and_then(|_| git(&folder, &["add", "-A"]))).flatten();
        if add.is_some() {
            git(&folder, &["commit", "-q", "-m", "first"]);
        }
        let (writes, _) = changes(&old, &new);
        let changed: Files = writes.iter().map(|n| (n.clone(), new[n].clone())).collect();
        let t = std::time::Instant::now();
        write_all(&folder, &changed);
        let edit = ms(t);
        let status = add.and(git(&folder, &["status", "--porcelain"]));
        let clone = add.and_then(|_| git(&dir, &["clone", "-q", &format!("g{size}"), &format!("g{size}-cloned")]));
        println!("| prototype, groups of {size} | {} | {} / {} | {first:.0} | {open:.0} | n/a | {edit:.0} ({} files, {}) | {} / {} / {} |", old.len(), mb(bytes(&old)), mb(on_disk(&old)), writes.len(), mb(bytes(&changed)), cell(add), cell(status), cell(clone));
        let _ = std::fs::remove_dir_all(&folder);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_layout_1_folder_opens_and_is_saved_as_layout_2() {
    let dir = temp_dir("folder-layout-1");
    let index = dir.join("plant").join("Plant.oecp");
    let prj = with_document();
    let new = split(&prj).unwrap();
    write(&index, &crate::storage::tests::layout_1(&new)).unwrap();
    let old = read(&index).unwrap();
    assert!(old != new);
    let (back, _, tracked) = open_tracked(&index).unwrap();
    assert!(back == prj);
    // The first save writes every file again in the new form; the next changes nothing.
    let mut tracked = Some(tracked);
    let saved = save_tracked(&index, &back, &mut tracked).unwrap();
    assert!(saved.changed > 0 && saved.foreign == 0);
    assert!(read(&index).unwrap() == new);
    assert_eq!(save_tracked(&index, &back, &mut tracked).unwrap().changed, 0);
}

/// The benchmark on a small project, so that its code keeps working.
#[test]
fn the_storage_benchmark_runs_on_a_small_project() {
    storage_benchmark(4, 40, false, None);
    storage_benchmark(4, 40, false, Some(64));
}

/// The benchmark at the size of the environment (`OEC_PAGES`, `OEC_DEVICES`, `OEC_GROUP` 1, 16, 64 or 256
/// for the group size of the cables and of the prototype, all four of the prototype without it, `OEC_GIT=0` without git).
#[test]
#[ignore]
fn storage_benchmark_at_the_size_of_the_environment() {
    let group = std::env::var("OEC_GROUP").ok().map(|g| g.parse::<u64>().unwrap_or(0));
    assert!(group.is_none_or(|g| matches!(g, 1 | 16 | 64 | 256)), "OEC_GROUP must be 1, 16, 64 or 256");
    storage_benchmark(env_usize("OEC_PAGES", 20), env_usize("OEC_DEVICES", 200), env_usize("OEC_GIT", 1) != 0, group);
}

/// The files of a split project as a browser lists a picked folder.
fn picked_folder(prefix: &str, prj: &Project) -> Vec<(String, Vec<u8>)> {
    split(prj).unwrap().into_iter().map(|(name, content)| (if name == INDEX { format!("{prefix}plant.oecp") } else { format!("{prefix}{name}") }, content)).collect()
}

#[test]
fn a_picked_folder_opens_its_split_project() {
    let prj = with_document();
    let mut files = picked_folder("plant/", &prj);
    files.push(("plant/readme.md".into(), b"notes".to_vec()));
    files.push(("plant/.git/x/y.oecp".into(), b"{}".to_vec()));
    files.push(("plant/backup/plant.oecp".into(), b"{}".to_vec()));
    let (opened, _) = open_picked("plant.oecp", files.clone()).unwrap();
    assert_eq!(opened.pages.len(), prj.pages.len());
    assert_eq!(opened.to_json(), prj.to_json());

    // Only the files of the project are read.
    let paths: Vec<String> = files.iter().map(|(path, _)| path.clone()).collect();
    let picked = pick("plant.oecp", &paths).unwrap();
    assert_eq!(picked.len(), split(&prj).unwrap().len());
    assert!(picked.iter().all(|(at, _)| !paths[*at].contains("readme") && !paths[*at].contains(".git") && !paths[*at].contains("backup")));

    // The project picked as a file is the one opened, else any at the top.
    let mut two = picked_folder("all/a/", &prj);
    two.extend(picked_folder("all/b/", &demo_project()).into_iter().map(|(path, content)| (path.replace("plant.oecp", "other.oecp"), content)));
    assert_eq!(open_picked("other.oecp", two.clone()).unwrap().0.pages.len(), demo_project().pages.len());
    let err = open_picked("third.oecp", two).unwrap_err();
    assert!(err.contains("several"), "{err}");
    let err = open_picked("plant.oecp", vec![("docs/readme.md".into(), Vec::new())]).unwrap_err();
    assert!(err.contains(".oecp"), "{err}");
}

#[test]
fn a_picked_folder_with_a_stopped_save_is_refused() {
    let mut files = picked_folder("plant/", &with_document());
    files.push((format!("plant/sub/{JOURNAL}"), b"{}".to_vec()));
    assert!(open_picked("plant.oecp", files.clone()).is_ok(), "a journal of another folder");
    files.push((format!("plant/{JOURNAL}"), b"{}".to_vec()));
    assert_eq!(open_picked("plant.oecp", files).unwrap_err(), save_stopped());
}

#[test]
fn a_save_writes_the_changed_files_and_removes_the_gone_ones() {
    let prj = with_document();
    let (index, files) = read_picked("plant.oecp", picked_folder("plant/", &prj)).unwrap();
    assert_eq!(index, "plant/plant.oecp");
    assert_eq!(files, split(&prj).unwrap());
    assert_eq!(changes(&files, &files), (Vec::new(), Vec::new()));
    let mut edited = prj.clone();
    edited.info.description = "Changed".into();
    edited.pages.pop();
    let (writes, removes) = changes(&files, &split(&edited).unwrap());
    assert!(writes.contains(&INDEX.to_string()), "{writes:?}");
    assert!(!writes.iter().any(|name| name.starts_with("pages/")), "unchanged pages are not written: {writes:?}");
    assert!(!removes.is_empty() && removes.iter().all(|name| !split(&edited).unwrap().contains_key(name)), "{removes:?}");
}
