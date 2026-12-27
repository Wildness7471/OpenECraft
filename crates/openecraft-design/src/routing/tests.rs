use super::*;
use crate::symlib::{UserPin, UserSymbol};

#[test]
fn the_wires_of_a_replaced_symbol_stay_square() {
    let mut start = Project::default();
    for (key, pins) in [("user:a", [(0.0, "1"), (8.0, "2")]), ("user:b", [(4.0, "1"), (16.0, "2")])] {
        let pins = pins.map(|(x, label)| UserPin { pos: p(x, -8.0), label: label.into(), ..Default::default() });
        start.symbols.push(UserSymbol { key: key.into(), pins: pins.into(), ..Default::default() });
    }
    for (id, x) in [(1, 100.0), (2, 160.0)] {
        start.pages[0].symbols.push(SymbolInst { id, sym: "user:a".into(), pos: p(x, 100.0), tag: format!("-A{id}"), pins: vec!["1".into(), "2".into()], ..Default::default() });
        for (k, x) in [(0, x), (1, x + 8.0)] {
            start.pages[0].wires.push(Wire { id: 10 * id + k, a: p(x, 64.0), b: p(x, 92.0), ..Default::default() });
        }
    }
    start.fix_next_id();
    let check = |prj: &Project, xs: &[f32]| {
        let wires = &prj.pages[0].wires;
        assert!(wires.iter().all(|w| upright(w) || level(w)), "{wires:?}");
        for q in xs.iter().map(|x| p(*x, 92.0)) {
            assert!(wires.iter().any(|w| w.a.same(q) || w.b.same(q)), "{q:?}: {wires:?}");
        }
    };
    let mut prj = start.clone();
    replace_symbol(&mut prj, 0, 1, "user:b").unwrap();
    check(&prj, &[104.0, 116.0, 160.0, 168.0]);

    let mut prj = start;
    assert_eq!(replace_symbol_for_all(&mut prj, "user:a", "user:b", &BTreeSet::new()).unwrap().replaced, 2);
    check(&prj, &[104.0, 116.0, 164.0, 176.0]);
}
