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
    for i in 0..450 {
        prj.info.name = i.to_string();
        h.track(&prj, true);
    }
    assert_eq!(h.undo_steps(), 200);
    assert_eq!(h.log().len(), 400);
    assert_eq!(h.log().entries().last().unwrap().seq, 450);
    assert_eq!(h.log().entries()[0].seq, 51);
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

#[test]
fn undo_and_redo_keep_the_log_bounded() {
    let mut prj = Project::default();
    let mut h = History::new(&prj);
    for i in 0..3 {
        prj.info.name = i.to_string();
        h.track(&prj, true);
    }
    for _ in 0..500 {
        h.undo(&mut prj);
        h.redo(&mut prj);
    }
    assert_eq!(h.log().len(), 400);
}

/// The snapshot history this one replaced, as the reference of the differential test.
struct Snapshots {
    undo: Vec<(Project, u64)>,
    redo: Vec<(Project, u64)>,
    committed: Project,
    state: u64,
    next_state: u64,
    rev: u64,
}

impl Snapshots {
    fn new(prj: &Project) -> Snapshots {
        Snapshots { undo: Vec::new(), redo: Vec::new(), committed: prj.clone(), state: 1, next_state: 2, rev: 1 }
    }

    fn track(&mut self, prj: &Project) {
        if *prj == self.committed {
            return;
        }
        let prev = std::mem::replace(&mut self.committed, prj.clone());
        self.next_state += 1;
        let state = self.next_state - 1;
        self.undo.push((prev, std::mem::replace(&mut self.state, state)));
        if self.undo.len() > MAX_STEPS {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.rev += 1;
    }

    fn rebase(&mut self, prj: &mut Project, f: impl Fn(&Project) -> Project) {
        let mut next = self.next_state;
        for (p, id) in self.undo.iter_mut().chain(self.redo.iter_mut()) {
            *p = f(p);
            *id = next;
            next += 1;
        }
        self.committed = f(&self.committed);
        self.state = next;
        self.next_state = next + 1;
        *prj = f(prj);
        self.rev += 1;
    }

    fn undo(&mut self, prj: &mut Project) {
        if let Some((prev, id)) = self.undo.pop() {
            self.redo.push((std::mem::replace(&mut self.committed, prev), std::mem::replace(&mut self.state, id)));
            *prj = self.committed.clone();
            self.rev += 1;
        }
    }

    fn redo(&mut self, prj: &mut Project) {
        if let Some((next, id)) = self.redo.pop() {
            self.undo.push((std::mem::replace(&mut self.committed, next), std::mem::replace(&mut self.state, id)));
            *prj = self.committed.clone();
            self.rev += 1;
        }
    }
}

/// Edits one of several fields, by a number.
fn edit(prj: &mut Project, n: u64) {
    match n % 4 {
        0 => prj.info.name = format!("name {n}"),
        1 => {
            let i = (n as usize / 4) % prj.pages.len();
            prj.pages[i].description = format!("page {n}");
        }
        2 => prj.wire_colors = !prj.wire_colors,
        _ => prj.cables.push(Default::default()),
    }
}

#[test]
fn behaves_like_the_snapshot_history_on_a_recorded_session() {
    let mut a = crate::sample::bench_project(6, 3);
    let mut b = a.clone();
    let mut new = History::new(&a);
    let mut old = Snapshots::new(&b);
    let mut seed = 12345u64;
    for step in 0..500u64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        match (seed >> 33) % 10 {
            0..=4 => {
                edit(&mut a, step);
                edit(&mut b, step);
                new.track(&a, true);
                old.track(&b);
            }
            5 | 6 => {
                new.undo(&mut a);
                old.undo(&mut b);
            }
            7 | 8 => {
                new.redo(&mut a);
                old.redo(&mut b);
            }
            _ => {
                let f = |p: &Project| {
                    let mut p = p.clone();
                    p.info.company = format!("remote {}", step % 5);
                    p
                };
                new.rebase(&mut a, f);
                old.rebase(&mut b, f);
            }
        }
        assert_eq!(a, b, "project at step {step}");
        assert_eq!(new.committed(), &old.committed, "committed at step {step}");
        assert_eq!((new.rev, new.state()), (old.rev, old.state), "rev and state at step {step}");
        assert_eq!((new.undo_steps(), new.redo_steps()), (old.undo.len(), old.redo.len()), "steps at step {step}");
    }
}

/// Baseline of the plan: a commit costs about what the snapshot history cost (a clone and
/// a comparison of the project), not a multiple of it. Generous bound: timing varies.
#[test]
fn a_commit_costs_about_a_clone_and_a_comparison() {
    use std::time::Instant;
    let mut prj = crate::sample::bench_project(120, 1);
    let mut h = History::new(&prj);
    let n = 30;
    let t = Instant::now();
    for i in 0..n {
        prj.pages[i % 120].description = format!("edit {i}");
        h.track(&prj, true);
    }
    let engine = t.elapsed();
    let t = Instant::now();
    let mut committed = prj.clone();
    for i in 0..n {
        prj.pages[i % 120].description = format!("again {i}");
        if prj != committed {
            committed = prj.clone();
        }
    }
    let snapshot = t.elapsed();
    assert!(engine < snapshot * 8 + std::time::Duration::from_millis(50), "engine {engine:?}, snapshot {snapshot:?}");
}

#[test]
fn replacing_the_project_clears_undo_and_logs_one_entry() {
    let mut prj = Project::default();
    let mut h = History::new(&prj);
    prj.info.name = "A".into();
    h.track(&prj, true);
    h.undo(&mut prj);
    let (rev, state) = (h.rev, h.state());
    let mut other = Project::default();
    other.info.name = "Other".into();
    h.replace(&other, "open");
    assert!(h.rev > rev && h.state() != state);
    assert_eq!((h.can_undo(), h.can_redo()), (false, false));
    assert_eq!(h.committed(), &other);
    assert_eq!(h.log().len(), 1);
    let txn = &h.log().entries()[0].txn;
    assert_eq!(txn.command, "open");
    assert!(matches!(txn.ops[0], Op::ReplaceProject));
}

#[test]
fn a_group_of_changes_is_one_undo_step() {
    let mut prj = Project::default();
    let mut h = History::new(&prj);
    prj.info.name = "A".into();
    h.track(&prj, true);
    h.begin_group();
    assert!(!h.track(&prj, true) && h.in_group());
    for name in ["B", "C", "D"] {
        prj.info.name = name.into();
        assert!(h.track(&prj, true));
    }
    h.end_group();
    assert_eq!(h.undo_steps(), 2);
    h.undo(&mut prj);
    assert_eq!(prj.info.name, "A");
    h.redo(&mut prj);
    assert_eq!(prj.info.name, "D");
    // After the group every change is a step again.
    prj.info.name = "E".into();
    h.track(&prj, true);
    assert_eq!(h.undo_steps(), 3);
}

#[test]
fn undo_inside_a_group_starts_a_new_step() {
    let mut prj = Project::default();
    let mut h = History::new(&prj);
    let initial = prj.info.name.clone();
    h.begin_group();
    prj.info.name = "A".into();
    h.track(&prj, true);
    h.undo(&mut prj);
    assert_eq!(prj.info.name, initial);
    prj.info.name = "B".into();
    h.track(&prj, true);
    prj.info.name = "C".into();
    h.track(&prj, true);
    h.end_group();
    assert_eq!(h.undo_steps(), 1);
    h.undo(&mut prj);
    assert_eq!(prj.info.name, initial);
}

#[test]
fn a_step_known_to_hold_its_ops_only_compares_the_pages_they_name() {
    use crate::engine::{stats, PropRef, TypedOp, Value};
    let mut prj = crate::sample::bench_project(80, 1);
    let at = (prj.pages.len() / 2..).find(|&i| !prj.pages[i].symbols.is_empty()).unwrap();
    let (page, sym) = (prj.pages[at].id, prj.pages[at].symbols[0].id);
    let mut h = History::new(&prj);
    let before = prj.clone();
    let rev = h.rev;
    let step = |h: &mut History, prj: &mut Project, x: f32, known: bool| {
        let op = TypedOp::set(prj, sym, PropRef::SymbolPos, Value::Pos(crate::geom::p(x, 7.0))).unwrap();
        let op = Op::Typed(op);
        op.apply(prj).unwrap();
        h.set_known(known);
        stats::reset();
        assert!(h.track_ops(prj, vec![op], "move"));
        stats::counts()
    };
    // Without the claim the whole project is compared, with it the named page only.
    let whole = step(&mut h, &mut prj, 33.0, false);
    assert!(whole.pages_compared >= prj.pages.len(), "{whole:?}");
    let known = step(&mut h, &mut prj, 44.0, true);
    assert_eq!((known.pages_compared, known.projects_cloned), (1, 0), "{known:?}");
    // The claim is used up by the call, and the step is the same as the compared one.
    let again = step(&mut h, &mut prj, 55.0, false);
    assert!(again.pages_compared >= prj.pages.len());
    assert_eq!(h.committed(), &prj);
    assert!(h.changes_since(rev).contains(crate::changes::Input::Page(page)));
    for _ in 0..3 {
        h.undo(&mut prj);
    }
    assert_eq!(prj, before);
    for _ in 0..3 {
        h.redo(&mut prj);
    }
    assert_eq!(prj.pages[at].symbols[0].pos, crate::geom::p(55.0, 7.0));
}
