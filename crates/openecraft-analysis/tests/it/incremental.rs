//! The done-when of roadmap 2.4: after random sequences of edits on the sample projects,
//! the incremental result of every query (kept in one `QueryDb`) equals a fresh full
//! recompute. The seed is fixed and every table is compared in order.

use openecraft_analysis::{checks, reports};
use openecraft_core::analysis::{Analysis, QueryDb};
use openecraft_core::geom::p;
use openecraft_core::model::{PageKind, Project, ReportId};

/// xorshift64: the same sequence on every machine.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

fn schematics(prj: &Project) -> Vec<usize> {
    (0..prj.pages.len()).filter(|&i| prj.pages[i].kind == PageKind::Schematic).collect()
}

/// One random edit; returns what it did, for the message of a failure.
fn edit(prj: &mut Project, rng: &mut Rng) -> String {
    let pages = schematics(prj);
    let page = pages[rng.below(pages.len())];
    match rng.below(8) {
        0 | 1 if !prj.pages[page].symbols.is_empty() => {
            let i = rng.below(prj.pages[page].symbols.len());
            let d = p(10.0 * (rng.below(5) as f32 - 2.0), 10.0 * (rng.below(5) as f32 - 2.0));
            prj.pages[page].symbols[i].pos = prj.pages[page].symbols[i].pos + d;
            format!("move symbol {i} of page {page}")
        }
        2 if !prj.pages[page].wires.is_empty() => {
            let i = rng.below(prj.pages[page].wires.len());
            prj.pages[page].wires.remove(i);
            format!("remove wire {i} of page {page}")
        }
        3 if !prj.pages[page].symbols.is_empty() => {
            let i = rng.below(prj.pages[page].symbols.len());
            prj.pages[page].symbols[i].tag = format!("-Z{}", rng.below(9));
            format!("retag symbol {i} of page {page}")
        }
        4 => {
            let mut copy = prj.pages[page].clone();
            copy.id = prj.new_id();
            for s in &mut copy.symbols {
                s.id = prj.new_id();
            }
            for w in &mut copy.wires {
                w.id = prj.new_id();
            }
            prj.pages.push(copy);
            format!("copy page {page}")
        }
        5 if pages.len() > 1 => {
            prj.pages.remove(page);
            format!("remove page {page}")
        }
        6 => {
            let explicit = prj.pages[page].values.get("page.explicit_wire_junctions").is_some_and(|v| v == "true");
            prj.pages[page].values.insert("page.explicit_wire_junctions".into(), (!explicit).to_string());
            format!("toggle explicit junctions of page {page}")
        }
        _ => {
            let with_items: Vec<usize> = (0..prj.layout.enclosures.len()).filter(|&e| !prj.layout.enclosures[e].items.is_empty()).collect();
            if with_items.is_empty() {
                prj.info.name = format!("{} {}", prj.info.name, rng.below(9));
                return "rename the project".into();
            }
            let e = with_items[rng.below(with_items.len())];
            let i = rng.below(prj.layout.enclosures[e].items.len());
            prj.layout.enclosures[e].items[i].x += 5.0 * (rng.below(5) as f32 - 2.0);
            format!("move item {i} of enclosure {e}")
        }
    }
}

/// Every derived value of `a` (kept) and `b` (fresh) must be equal.
fn assert_same(prj: &Project, a: &mut Analysis, b: &mut Analysis, what: &str) {
    assert!(a.netlist == b.netlist, "netlist after {what}");
    assert!(a.open == b.open, "open netlist after {what}");
    assert!(a.index == b.index, "index after {what}");
    assert!(a.connections == b.connections, "connections after {what}");
    assert!(a.wiring == b.wiring, "wiring after {what}");
    assert!(a.open_wires == b.open_wires, "open wires after {what}");
    assert!(a.ends == b.ends, "ends after {what}");
    assert!(a.duct_fill == b.duct_fill, "duct fill after {what}");
    assert!(a.field == b.field, "field plan after {what}");
    assert!(a.changes == b.changes, "revision changes after {what}");
    assert!(a.routing == b.routing, "routing after {what}");
    let all = reports::builtin();
    a.set_reports(all.iter().cloned());
    b.set_reports(all.iter().cloned());
    for r in &all {
        assert!(a.report(prj, ReportId::new(&r.name)) == b.report(prj, ReportId::new(&r.name)), "report {} after {what}", r.name);
    }
}

fn run(name: &str, build: impl Fn() -> Project, seed: u64, steps: usize) {
    let (mut prj, mut rng, mut db) = (build(), Rng(seed), QueryDb::default());
    let all = checks::builtin();
    let mut log = vec!["the start".to_string()];
    for _ in 0..=steps {
        let what = format!("{name}: {}", log.join(", "));
        let mut kept = db.analyse(&prj);
        let mut fresh = Analysis::build(&prj);
        assert_same(&prj, &mut kept, &mut fresh, &what);
        for c in &all {
            let own = (c.run)(&prj, &fresh).unwrap_or_default();
            let incremental = db.checks_mut().issues(c, &prj).unwrap_or_else(|| (c.run)(&prj, &kept).unwrap_or_default());
            assert!(own == incremental, "check {} after {what}", c.name);
        }
        log.push(edit(&mut prj, &mut rng));
        log.drain(..log.len().saturating_sub(4));
    }
}

#[test]
fn random_edits_keep_every_query_equal_to_a_fresh_recompute() {
    run("demo", openecraft_core::sample::demo_project, 0x5eed_0001, 12);
    for (n, e) in openecraft_core::sample::EXAMPLES.iter().take(4).enumerate() {
        run(e.key, e.build, 0x5eed_0100 + n as u64, 6);
    }
}
