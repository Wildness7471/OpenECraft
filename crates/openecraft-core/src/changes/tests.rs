use super::*;
use crate::history::History;
use crate::model::Project;
use crate::sample::demo_project;

fn set(inputs: &[Input]) -> ChangeSet {
    ChangeSet(inputs.iter().copied().collect())
}

/// The demo project with a history, and the id of a page with symbols.
fn setup() -> (Project, History, u64) {
    let prj = demo_project();
    let page = prj.pages.iter().find(|p| !p.symbols.is_empty()).map(|p| p.id).unwrap();
    let h = History::new(&prj);
    (prj, h, page)
}

fn index(prj: &Project, page: u64) -> usize {
    prj.pages.iter().position(|p| p.id == page).unwrap()
}

#[test]
fn each_kind_of_edit_gives_its_exact_keys() {
    let (mut prj, mut h, page) = setup();
    let i = index(&prj, page);
    let mut edit = |prj: &mut Project, f: &dyn Fn(&mut Project)| {
        let rev = h.rev;
        f(prj);
        assert!(h.track(prj, true));
        h.changes_since(rev)
    };
    assert_eq!(edit(&mut prj, &|p| p.pages[i].symbols[0].pos.x += 10.0), set(&[Input::Page(page)]));
    assert_eq!(edit(&mut prj, &|p| p.pages[i].description.push('x')), set(&[Input::Page(page)]));
    assert_eq!(edit(&mut prj, &|p| p.parts.push(openecraft_parts::Part::default())), set(&[Input::Area("parts")]));
    assert_eq!(edit(&mut prj, &|p| p.wire_colors = !p.wire_colors), set(&[Input::Area("wire_colors")]));
}

#[test]
fn undo_and_redo_give_the_same_set() {
    let (mut prj, mut h, page) = setup();
    let before = h.rev;
    let i = index(&prj, page);
    prj.pages[i].name.push('x');
    h.track(&prj, true);
    let edited = h.rev;
    let done = h.changes_since(before);
    assert_eq!(done, set(&[Input::Page(page)]));
    h.undo(&mut prj);
    assert_eq!(h.changes_since(edited), done);
    let undone = h.rev;
    h.redo(&mut prj);
    assert_eq!(h.changes_since(undone), done);
    assert_eq!(h.changes_since(before), done);
}

#[test]
fn no_change_gives_an_empty_set() {
    let (prj, mut h, _) = setup();
    let rev = h.rev;
    assert!(!h.track(&prj, true));
    assert!(h.changes_since(rev).is_empty());
    assert!(h.changes_since(h.rev).is_empty());
}

#[test]
fn removed_and_moved_pages_and_the_layout() {
    let (mut prj, mut h, page) = setup();
    let rev = h.rev;
    let gone = prj.pages.remove(index(&prj, page));
    h.track(&prj, true);
    assert_eq!(h.changes_since(rev), set(&[Input::Page(gone.id), Input::Pages]));
    let rev = h.rev;
    prj.pages.reverse();
    h.track(&prj, true);
    assert_eq!(h.changes_since(rev), set(&[Input::Pages]));
    let rev = h.rev;
    prj.layout.ferrules = !prj.layout.ferrules;
    h.track(&prj, true);
    assert_eq!(h.changes_since(rev), set(&[Input::Layout]));
}

#[test]
fn a_revision_the_history_forgot_changes_everything() {
    let (mut prj, mut h, _) = setup();
    for n in 0..520 {
        prj.info.name = format!("n{n}");
        h.track(&prj, true);
    }
    assert_eq!(h.changes_since(1), ChangeSet::all());
    assert_eq!(h.changes_since(h.rev - 1), set(&[Input::Area("info")]));
}

#[test]
fn keys_differ_by_input_and_are_stable() {
    assert_ne!(Input::Page(1).key(), Input::Page(2).key());
    assert_ne!(Input::Page(1).key(), Input::Enclosure(1).key());
    assert_eq!(Input::Area("parts").key(), Input::Area("parts").key());
    assert_ne!(Input::Area("parts").key(), Input::Area("symbols").key());
}

#[test]
fn enclosures_and_pages_without_ids_still_report_an_edit() {
    let (mut prj, mut h, _) = setup();
    prj.layout.enclosures = vec![Default::default(), Default::default()];
    h.track(&prj, true);
    let rev = h.rev;
    prj.layout.enclosures[0].name = "+A".into();
    h.track(&prj, true);
    assert_eq!(h.changes_since(rev), set(&[Input::Layout]));
    prj.pages[0].id = 0;
    prj.pages[1].id = 0;
    h.track(&prj, true);
    let rev = h.rev;
    prj.pages[0].description = "x".into();
    h.track(&prj, true);
    assert_eq!(h.changes_since(rev), set(&[Input::Pages]));
}

#[test]
fn replacing_the_project_changes_everything() {
    let mut h = History::new(&demo_project());
    let rev = h.rev;
    h.replace(&Project::default(), "open");
    assert_eq!(h.changes_since(rev), ChangeSet::all());
    assert!(h.changes_since(h.rev).is_empty());
}
