use super::*;
use crate::objectid::{self, counter_of};
use crate::model::{Page, PageKind};
use crate::sample::demo_project;
use crate::storage::{self, Files};
use crate::store::layout::ProjectFolder;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("openecraft-workcopy-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// A computer: its settings folder.
fn computer(root: &Path, name: &str) -> PathBuf {
    root.join(format!("settings-{name}"))
}

/// A project folder with the demo; returns its folder and manifest.
fn project(root: &Path) -> (PathBuf, PathBuf) {
    let dir = root.join("origin");
    let folder = ProjectFolder::create(&dir, &demo_project()).unwrap();
    let manifest = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).find(|p| crate::store::layout::is_manifest(p)).unwrap();
    assert!(!folder.manifest.id.is_empty());
    (dir, manifest)
}

fn id_of(manifest: &Path) -> String {
    ProjectFolder::open(manifest).unwrap().manifest.id
}

/// Opens the folder `dir` on the computer `settings` and takes the number `want`.
fn open(dir: &Path, settings: &Path, project: &str, want: u16) -> (WorkCopy, Opened) {
    WorkCopy::open_with(dir, settings, project, &mut || want).unwrap()
}

fn load(manifest: &Path) -> Project {
    ProjectFolder::open(manifest).unwrap().load().unwrap().project
}

/// Adds a page as the client of `copy`.
fn add_page(prj: &mut Project, name: &str) -> u64 {
    let id = prj.new_id();
    prj.pages.push(Page::new(id, name, name, PageKind::Schematic));
    id
}

/// The files of a merge of two sides of a split project (what the merge driver does).
fn merge_files(base: &Files, ours: &Files, theirs: &Files) -> Files {
    let names: BTreeSet<&String> = base.keys().chain(ours.keys()).chain(theirs.keys()).collect();
    let mut out = Files::new();
    for name in names {
        let (b, o, t) = (base.get(name), ours.get(name), theirs.get(name));
        let merged = if o == t {
            o.cloned()
        } else if b == o {
            t.cloned()
        } else if b == t {
            o.cloned()
        } else {
            let m = storage::merge::merge_file(name, b.map_or(&[][..], |b| b), o.unwrap(), t.unwrap()).unwrap();
            assert!(m.conflicts.is_empty(), "{name}: {:?}", m.conflicts);
            Some(m.content)
        };
        out.extend(merged.map(|c| (name.clone(), c)));
    }
    out
}

fn unique(prj: &Project) -> bool {
    let ids = prj.object_ids();
    ids.iter().collect::<BTreeSet<_>>().len() == ids.len()
}

#[test]
fn the_first_copy_takes_client_0_and_a_clone_a_number_of_its_own() {
    let root = temp_dir("first");
    let (origin, manifest) = project(&root);
    let key = id_of(&manifest);
    let (first, opened) = open(&origin, &computer(&root, "a"), &key, 7);
    assert_eq!((first.client, opened), (0, Opened::Registered));
    assert_eq!(table(&origin).keys().copied().collect::<Vec<_>>(), [0]);
    // Another computer clones the folder: it takes a random unused number, not 0 or 7.
    let clone = root.join("clone");
    copy_dir(&origin, &clone);
    let (second, opened) = open(&clone, &computer(&root, "b"), &key, 0);
    assert_eq!(opened, Opened::Registered);
    assert!(second.client != 0, "0 is taken");
    // The computer IDs are random and differ.
    let (a, b) = (computer_id(&computer(&root, "a")).unwrap(), computer_id(&computer(&root, "b")).unwrap());
    assert!(a != b && a.len() == 32);
    assert_eq!(table(&clone)[&second.client], b);
    assert_eq!(table(&clone)[&0], a);
}

#[test]
fn two_clones_that_add_objects_apart_merge_without_an_id_used_twice() {
    let root = temp_dir("merge");
    let (origin, manifest) = project(&root);
    let key = id_of(&manifest);
    let base = load(&manifest);
    // The computer that made the project has client 0.
    assert_eq!(open(&origin, &computer(&root, "origin"), &key, 0).0.client, 0);
    let (mut sides, mut saved) = (Vec::new(), Vec::new());
    for (name, want) in [("a", 7u16), ("b", 9)] {
        let dir = root.join(name);
        copy_dir(&origin, &dir);
        let manifest = dir.join(manifest.file_name().unwrap());
        let (mut copy, _) = open(&dir, &computer(&root, name), &key, want);
        let mut prj = load(&manifest);
        copy.apply(&mut prj);
        add_page(&mut prj, name);
        add_page(&mut prj, &format!("{name}2"));
        copy.save(&prj).unwrap();
        ProjectFolder::open(&manifest).unwrap().save(&prj).unwrap();
        saved.push(copy.client);
        sides.push(prj);
    }
    assert_eq!(saved, [7, 9]);
    let files = merge_files(&storage::split(&base).unwrap(), &storage::split(&sides[0]).unwrap(), &storage::split(&sides[1]).unwrap());
    let merged = storage::join(&files).unwrap().0;
    assert!(unique(&merged));
    assert_eq!(merged.pages.len(), base.pages.len() + 4);
    // Both copies registered their number: a merge brings both client files together.
    let (a, b) = (table(&root.join("a")), table(&root.join("b")));
    assert!(a.contains_key(&7) && b.contains_key(&9) && !a.contains_key(&9));
}

#[test]
fn a_reclone_reuses_its_number_and_the_counter_goes_on() {
    let root = temp_dir("reclone");
    let (origin, manifest) = project(&root);
    let key = id_of(&manifest);
    let settings = computer(&root, "a");
    let (mut copy, _) = open(&origin, &settings, &key, 0);
    let mut prj = load(&manifest);
    copy.apply(&mut prj);
    let used: Vec<u64> = (0..5).map(|_| prj.new_id()).collect();
    copy.save(&prj).unwrap();
    // The clone is of a state without those objects (they were never pushed, or were deleted),
    // from a remote that has the client file.
    let again = root.join("again");
    copy_dir(&origin, &again);
    let (reopened, opened) = open(&again, &settings, &key, 12345);
    assert_eq!((reopened.client, opened), (0, Opened::Known));
    let mut old = load(&again.join(manifest.file_name().unwrap()));
    reopened.apply(&mut old);
    let next = old.new_id();
    assert!(used.iter().all(|id| *id < next), "{used:?} {next}");
    // A clone without the record (another computer folder state) still finds its number in the folder.
    let (fresh, opened) = open(&again, &computer(&root, "a"), "another-project", 3);
    assert_eq!((fresh.client, opened), (0, Opened::Known));
}

#[test]
fn a_simulated_clash_on_pull_renumbers_the_local_copy_and_the_merge_succeeds() {
    let root = temp_dir("clash");
    let (origin, manifest) = project(&root);
    // An old folder without client files: both computers open it and take the same number
    // before either pushed.
    std::fs::remove_dir_all(origin.join(CLIENTS)).ok();
    let key = id_of(&manifest);
    let base = load(&manifest);
    let mut sides = Vec::new();
    for name in ["a", "b"] {
        let dir = root.join(name);
        copy_dir(&origin, &dir);
        let manifest = dir.join(manifest.file_name().unwrap());
        let (mut copy, opened) = open(&dir, &computer(&root, name), &key, 5);
        assert_eq!((copy.client, opened), (0, Opened::Registered));
        // Both took 0: made like a number picked twice.
        let mut prj = load(&manifest);
        copy.apply(&mut prj);
        add_page(&mut prj, name);
        let dev = prj.new_id();
        prj.pages.last_mut().unwrap().texts.push(crate::model::TextItem { id: dev, ..Default::default() });
        copy.save(&prj).unwrap();
        sides.push((dir, manifest, copy, prj));
    }
    assert!(sides[0].3.pages.last().unwrap().id == sides[1].3.pages.last().unwrap().id, "the same id for two objects");
    // A pushes first; B pulls: the client file of A takes the place of the file of B.
    let (a_dir, a_prj) = (sides[0].0.clone(), sides[0].3.clone());
    let (b_dir, _, b_copy, b_prj) = &mut sides[1];
    std::fs::copy(a_dir.join(CLIENTS).join("0.json"), b_dir.join(CLIENTS).join("0.json")).unwrap();
    let (mut renewed, opened) = open(b_dir, &computer(&root, "b"), &key, 77);
    assert_eq!(opened, Opened::Clash { from: 0 });
    assert_eq!(renewed.client, 77);
    assert!(b_copy.client == 0);
    let renumbered = renewed.renumber_unpushed(b_prj, &base, 0).unwrap();
    assert_eq!(renumbered, 2);
    assert_eq!(b_prj.claim.client, 77);
    assert!(b_prj.pages.iter().filter(|p| client_of(p.id) == 77).count() == 1);
    // The references went along: the text on the page has the new client too.
    assert!(b_prj.pages.last().unwrap().texts.iter().all(|t| client_of(t.id) == 77));
    // Nothing of the old project was renumbered, the objects of the new client count from 0.
    assert!(base.object_ids().iter().all(|id| b_prj.object_ids().contains(id)));
    assert_eq!(counter_of(b_prj.pages.last().unwrap().id), 0);
    // The merge brings both sides together with no id used twice.
    let files = merge_files(&storage::split(&base).unwrap(), &storage::split(&a_prj).unwrap(), &storage::split(b_prj).unwrap());
    let merged = storage::join(&files).unwrap().0;
    assert!(unique(&merged));
    assert_eq!(merged.pages.len(), base.pages.len() + 2);
    // The new number is registered for B, and the next object counts on.
    assert_eq!(table(b_dir)[&77], computer_id(&computer(&root, "b")).unwrap());
    assert_eq!(b_prj.new_id(), make(77, 2));
    // Opened again, B has its new number.
    assert_eq!(open(b_dir, &computer(&root, "b"), &key, 1).1, Opened::Known);
}

#[test]
fn no_id_is_reused_after_a_branch_switch() {
    let root = temp_dir("branch");
    let (origin, manifest) = project(&root);
    let key = id_of(&manifest);
    let settings = computer(&root, "a");
    let main = load(&manifest);
    let (mut copy, _) = open(&origin, &settings, &key, 0);
    let mut prj = main.clone();
    copy.apply(&mut prj);
    let ids: Vec<u64> = (0..3).map(|_| add_page(&mut prj, "x")).collect();
    copy.save(&prj).unwrap();
    // Switching to the branch without those pages loads the older project.
    let (copy, _) = open(&origin, &settings, &key, 0);
    let mut switched = main;
    copy.apply(&mut switched);
    let next = switched.new_id();
    assert!(ids.iter().all(|id| *id < next));
    // Also when the branch has no client file: the number is registered again.
    std::fs::remove_dir_all(origin.join(CLIENTS)).unwrap();
    let (copy, opened) = open(&origin, &settings, &key, 0);
    assert_eq!((copy.client, opened), (0, Opened::Registered));
    let mut again = load(&manifest);
    copy.apply(&mut again);
    assert!(again.new_id() > *ids.last().unwrap());
}

#[test]
fn a_second_session_continues_the_open_blocks() {
    let root = temp_dir("blocks");
    let (origin, manifest) = project(&root);
    let key = id_of(&manifest);
    let settings = computer(&root, "a");
    let (mut copy, _) = open(&origin, &settings, &key, 0);
    let mut prj = load(&manifest);
    copy.apply(&mut prj);
    let first: Vec<u64> = (0..3).map(|_| copy.block_id(&mut prj, "devices", 16)).collect();
    let cable = copy.block_id(&mut prj, "cables", 16);
    let plain = prj.new_id();
    copy.save(&prj).unwrap();
    assert!(first.windows(2).all(|w| w[1] == w[0] + 1) && first[0].is_multiple_of(16));
    assert!(cable / 16 != first[0] / 16 && plain > cable);
    // A new session: the block of the kind goes on, it does not start another one.
    let (mut copy, _) = open(&origin, &settings, &key, 0);
    let mut prj = load(&manifest);
    copy.apply(&mut prj);
    let second: Vec<u64> = (0..13).map(|_| copy.block_id(&mut prj, "devices", 16)).collect();
    assert_eq!(second[0], first[2] + 1);
    assert!(second.iter().all(|id| *id / 16 == first[0] / 16));
    // The block is full: the next record starts the next free aligned block.
    let next = copy.block_id(&mut prj, "devices", 16);
    assert!(next / 16 > first[0] / 16 && next.is_multiple_of(16) && !second.contains(&next) && next > plain);
    // A block of another size is another block.
    assert!(copy.block_id(&mut prj, "devices", 64).is_multiple_of(64));
}

#[test]
fn an_older_folder_with_a_counter_file_opens_and_stops_writing_it() {
    let root = temp_dir("legacy");
    let (origin, manifest) = project(&root);
    let key = id_of(&manifest);
    let counter = origin.join("data/next_id.json");
    std::fs::write(&counter, "5000\n").unwrap();
    std::fs::remove_dir_all(origin.join(CLIENTS)).ok();
    let mut prj = load(&manifest);
    assert_eq!(prj.next_id, 5000);
    let (copy, opened) = open(&origin, &computer(&root, "a"), &key, 3);
    assert_eq!((copy.client, opened), (0, Opened::Registered));
    copy.apply(&mut prj);
    assert_eq!(prj.new_id(), 5000);
    // A save does not write the file again: it goes.
    ProjectFolder::open(&manifest).unwrap().save(&prj).unwrap();
    assert!(!counter.exists());
    assert!(table(&origin).contains_key(&0));
    assert!(!std::fs::read_to_string(&manifest).unwrap().contains("next_id"));
}

#[test]
fn a_new_folder_has_no_counter_file_and_the_client_files_survive_saves() {
    let root = temp_dir("files");
    let (origin, manifest) = project(&root);
    let key = id_of(&manifest);
    assert!(!origin.join("data/next_id.json").exists());
    let (copy, _) = open(&origin, &computer(&root, "a"), &key, 0);
    let mut prj = load(&manifest);
    copy.apply(&mut prj);
    add_page(&mut prj, "x");
    let folder = ProjectFolder::open(&manifest).unwrap();
    let saved = folder.save(&prj).unwrap();
    assert_eq!(saved.foreign, 0);
    assert_eq!(std::fs::read_to_string(origin.join(CLIENTS).join("0.json")).unwrap().trim(), format!("{{\"computer\":\"{}\"}}", computer_id(&computer(&root, "a")).unwrap()));
    folder.load().unwrap();
    assert_eq!(folder.save(&prj).unwrap().foreign, 0);
    assert!(origin.join(CLIENTS).join("0.json").is_file());
}

#[test]
fn a_join_takes_the_lowest_unused_number() {
    let mut table = objectid::Clients::default();
    table.0.push(objectid::Client { number: 3, name: "far".into() });
    table.0.push(objectid::Client { number: 40_000, name: "random".into() });
    assert_eq!(table.join("a"), Ok(1));
    assert_eq!(table.join("b"), Ok(2));
    assert_eq!(table.join("c"), Ok(4));
    assert_eq!(lowest_unused(0..=u16::MAX), None);
}

#[test]
fn a_copy_without_a_folder_takes_a_random_number_for_the_session() {
    let mut prj = demo_project();
    assert!(prj.claim_client(None).is_none());
    let client = prj.claim.client;
    assert!(client != 0 && prj.claim.place.is_some());
    let id = prj.new_id();
    assert_eq!(client_of(id), client);
    // Asked again, the number stays.
    prj.claim_client(None);
    assert_eq!(prj.claim.client, client);
}

#[test]
fn renumbering_changes_the_references_and_nothing_else() {
    renumber(5);
}

#[test]
fn renumbering_client_0_takes_the_device_ids_and_the_maps_too() {
    renumber(0);
}

fn renumber(from: u16) {
    let base = demo_project();
    let mut prj = base.clone();
    prj.use_client(from);
    let page = add_page(&mut prj, "new");
    let sym = prj.new_id();
    prj.pages.last_mut().unwrap().symbols.push(crate::model::SymbolInst { id: sym, sym: "contact_no".into(), tag: "-K9".into(), ..Default::default() });
    prj.sync_device_ids();
    let before = prj.object_ids();
    let root = temp_dir("renumber");
    let mut copy = WorkCopy { record_path: root.join("record.json"), client: 8, record: Record::default() };
    let n = copy.renumber_unpushed(&mut prj, &base, from).unwrap();
    assert_eq!(n, 3, "the page, the symbol and the device of the tag");
    assert_eq!((prj.claim.client, copy.client), (8, 8));
    let after = prj.object_ids();
    assert_eq!(before.len(), after.len());
    assert!(!after.contains(&page) && after.iter().filter(|id| client_of(**id) == 8).count() == 3);
    assert!(after.iter().filter(|id| client_of(**id) != 8).all(|id| before.contains(id)));
    assert!(unique(&prj) && prj.device_id("-K9").is_some_and(|id| client_of(id) == 8));
}
