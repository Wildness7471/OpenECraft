use super::*;
use crate::engine::Op;

#[test]
fn steps_are_counted_for_the_undo_list() {
    let mut prj = Project::default();
    let mut h = History::new(&prj);
    assert_eq!((h.undo_steps(), h.redo_steps()), (0, 0));
    for name in ["A", "B", "C"] {
        prj.info.name = name.into();
        h.track(&prj, true);
    }
    assert_eq!(h.undo_steps(), 3);
    h.undo(&mut prj);
    h.undo(&mut prj);
    assert_eq!((h.undo_steps(), h.redo_steps()), (1, 2));
    assert_eq!(prj.info.name, "A");
}

#[test]
fn undo_redo_roundtrip() {
    let mut prj = Project::default();
    let mut h = History::new(&prj);
    prj.info.name = "A".into();
    h.track(&prj, false);
    assert!(!h.can_undo());
    h.track(&prj, true);
    prj.info.name = "B".into();
    h.track(&prj, true);
    h.undo(&mut prj);
    assert_eq!(prj.info.name, "A");
    h.redo(&mut prj);
    assert_eq!(prj.info.name, "B");
}

#[test]
fn rebase_changes_all_steps() {
    let mut prj = Project::default();
    let mut h = History::new(&prj);
    prj.info.name = "A".into();
    h.track(&prj, true);
    prj.info.name = "B".into();
    h.track(&prj, true);
    let rev = h.rev;
    h.rebase(&mut prj, |p| {
        let mut p = p.clone();
        p.info.company = "remote".into();
        p
    });
    assert!(h.rev > rev);
    assert_eq!(prj.info.company, "remote");
    h.undo(&mut prj);
    assert_eq!((prj.info.name.as_str(), prj.info.company.as_str()), ("A", "remote"));
    h.undo(&mut prj);
    assert_eq!(prj.info.company, "remote");
    h.redo(&mut prj);
    h.redo(&mut prj);
    assert_eq!((prj.info.name.as_str(), prj.info.company.as_str()), ("B", "remote"));
}

#[test]
fn undo_and_redo_bring_back_the_id_of_a_state() {
    let mut prj = Project::default();
    let mut h = History::new(&prj);
    let start = h.state();
    prj.info.name = "A".into();
    assert!(h.track(&prj, true));
    assert!(!h.track(&prj, true), "nothing new to commit");
    let a = h.state();
    assert_ne!(a, start);
    h.undo(&mut prj);
    assert_eq!(h.state(), start);
    h.redo(&mut prj);
    assert_eq!(h.state(), a);
    // A new change after undo is a new state, not the one undone.
    h.undo(&mut prj);
    prj.info.name = "B".into();
    h.track(&prj, true);
    assert!(h.state() != a && h.state() != start);
    h.rebase(&mut prj, |p| p.clone());
    let rebased = h.state();
    h.undo(&mut prj);
    assert_ne!(h.state(), start, "a rebased state is not the state before");
    h.redo(&mut prj);
    assert_eq!(h.state(), rebased);
}

#[test]
fn log_records_client_front_end_and_time_of_each_step() {
    let mut prj = Project::default();
    let mut h = History::new(&prj);
    h.client = ClientId(7);
    h.origin = Origin::Mcp;
    h.time_ms = 1234;
    prj.info.name = "A".into();
    h.track(&prj, true);
    h.origin = Origin::Editor;
    h.time_ms = 2000;
    prj.info.name = "B".into();
    h.track(&prj, true);
    h.undo(&mut prj);
    let e = h.log().entries();
    assert_eq!(e.len(), 3);
    assert_eq!((e[0].txn.client, e[0].txn.origin, e[0].txn.time_ms), (ClientId(7), Origin::Mcp, 1234));
    assert_eq!((e[1].txn.client, e[1].txn.origin, e[1].txn.time_ms), (ClientId(7), Origin::Editor, 2000));
    assert_eq!(e[2].kind, crate::engine::Kind::Undo);
}

#[test]
fn rebase_is_logged_and_is_no_undo_step() {
    let mut prj = Project::default();
    let mut h = History::new(&prj);
    prj.info.name = "A".into();
    h.track(&prj, true);
    h.rebase(&mut prj, |p| {
        let mut p = p.clone();
        p.info.company = "x".into();
        p
    });
    assert!(matches!(h.log().entries().last().unwrap().txn.ops[0], Op::Rebase(_)));
    assert_eq!(h.undo_steps(), 1);
    h.undo(&mut prj);
    assert!(!h.can_undo());
    assert_eq!((prj.info.name.as_str(), prj.info.company.as_str()), ("New project", "x"));
}

#[test]
fn steps_are_capped_at_200_and_the_log_is_bounded() {
    let mut prj = Project::default();
    let mut h = History::new(&prj);
    for i in 0..250 {
        prj.info.name = i.to_string();
        h.track(&prj, true);
    }
    assert_eq!(h.undo_steps(), 200);
    assert!(h.log().len() <= 400);
    assert_eq!(h.log().entries().last().unwrap().seq, 250);
}

#[test]
fn undo_keeps_the_id_floor_of_the_project() {
    let mut prj = Project::default();
    let mut h = History::new(&prj);
    prj.id_floor.0 = 99;
    prj.info.name = "A".into();
    h.track(&prj, true);
    h.undo(&mut prj);
    assert_eq!(prj.id_floor.0, 99);
}
