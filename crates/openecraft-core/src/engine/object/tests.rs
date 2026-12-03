use super::*;
use crate::engine::Op;
use crate::geom::p;
use crate::testkit::Kit;

/// Small deterministic generator (the core has no `rand`).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// A project of two pages with symbols, wires and a text.
fn project(seed: u64) -> Project {
    let mut k = Kit::new();
    let mut rng = Rng(seed | 1);
    let mut ids = Vec::new();
    for i in 0..4 + rng.below(4) {
        ids.push(k.sym("cb1", 20.0 * i as f32, 40.0, &format!("-F{i}"), ""));
    }
    for w in ids.windows(2) {
        k.wire((w[0], "2"), (w[1], "1"));
    }
    crate::ops::add_page(&mut k.prj, PageKind::Schematic, 1);
    let id = k.prj.new_id();
    k.prj.pages[0].texts.push(TextItem { id, text: "note".into(), ..Default::default() });
    k.prj
}

fn ids_of(prj: &Project) -> Vec<u64> {
    prj.pages.iter().flat_map(|pg| std::iter::once(pg.id).chain(pg.symbols.iter().map(|s| s.id)).chain(pg.wires.iter().map(|w| w.id)).chain(pg.texts.iter().map(|t| t.id))).collect()
}

/// A random op that applies to `prj`.
fn random_op(prj: &mut Project, rng: &mut Rng) -> TypedOp {
    let ids = ids_of(prj);
    let some = |rng: &mut Rng| ids[rng.below(ids.len())];
    let symbols: Vec<u64> = prj.pages.iter().flat_map(|pg| pg.symbols.iter().map(|s| s.id)).collect();
    loop {
        let op = match rng.below(12) {
            0 => {
                let id = prj.new_id();
                let pg = prj.pages[rng.below(prj.pages.len())].id;
                Some(TypedOp::create(prj, pg, Object::Text(Box::new(TextItem { id, text: "x".into(), ..Default::default() }))))
            }
            1 => {
                let id = prj.new_id();
                let sym = SymbolInst { id, sym: "cb1".into(), tag: "-Z".into(), ..Default::default() };
                let (pg, n) = (rng.below(prj.pages.len()), rng.below(3));
                let at = Place { parent: prj.pages[pg].id, index: n.min(prj.pages[pg].symbols.len()) };
                Some(TypedOp::Create { at, object: Object::Symbol(Box::new(sym)) })
            }
            2 => {
                let id = prj.new_id();
                let page = Page { id, name: "new".into(), ..Default::default() };
                Some(TypedOp::Create { at: Place { parent: PROJECT, index: rng.below(prj.pages.len() + 1) }, object: Object::Page(Box::new(page)) })
            }
            3 => TypedOp::delete(prj, some(rng)),
            4 if !symbols.is_empty() => {
                let id = symbols[rng.below(symbols.len())];
                let (prop, v) = match rng.below(6) {
                    0 => (PropRef::SymbolTag, Value::Text(format!("-T{}", rng.below(99)))),
                    1 => (PropRef::SymbolLabel, Value::Text("L".into())),
                    2 => (PropRef::SymbolFunctionText, Value::Text("f".into())),
                    3 => (PropRef::SymbolPos, Value::Pos(p(rng.below(50) as f32, 3.0))),
                    4 => (PropRef::SymbolRot, Value::Quarters(rng.below(4) as u8)),
                    _ => (PropRef::SymbolMirror, Value::Flag(rng.below(2) == 1)),
                };
                TypedOp::set(prj, id, prop, v)
            }
            5 => {
                let id = prj.pages[rng.below(prj.pages.len())].id;
                TypedOp::set(prj, id, PropRef::PageName, Value::Text(format!("P{}", rng.below(9))))
            }
            6 if !symbols.is_empty() => {
                let id = symbols[rng.below(symbols.len())];
                let (from, _) = find(prj, id).unwrap();
                // Pages may have been deleted: then there is nowhere to move to.
                prj.pages.iter().find(|pg| pg.id != from.parent).map(|to_page| TypedOp::Move { object: id, from, to: Place { parent: to_page.id, index: to_page.symbols.len().min(rng.below(3)) } })
            }
            7 => {
                let pg = &prj.pages[rng.below(prj.pages.len())];
                if pg.symbols.len() < 2 {
                    None
                } else {
                    let (from, to) = (rng.below(pg.symbols.len()), rng.below(pg.symbols.len()));
                    (from != to).then_some(TypedOp::Reorder { object: pg.symbols[from].id, parent: pg.id, from, to })
                }
            }
            9 => {
                let tags: Vec<String> = prj.devices.keys().cloned().collect();
                let (tag, row) = if tags.is_empty() || rng.below(3) == 0 { (format!("-D{}", rng.below(99)), None) } else { let t = tags[rng.below(tags.len())].clone(); let r = prj.devices.get(&t).cloned(); (t, r) };
                let changed = DeviceData { description: format!("d{}", rng.below(5)), ..Default::default() };
                let after = if row.is_some() && rng.below(3) == 0 { None } else { Some(Box::new(changed)) };
                (row.as_ref() != after.as_deref()).then(|| TypedOp::Device { tag, before: row.map(Box::new), after })
            }
            10 => {
                let n = prj.parts.len();
                let part = Part { number: format!("P{}", rng.below(5)), ..Default::default() };
                match rng.below(3) {
                    0 => Some(TypedOp::PartRow { at: rng.below(n + 1), before: None, after: Some(Box::new(part)) }),
                    _ if n == 0 => None,
                    1 => {
                        let at = rng.below(n);
                        Some(TypedOp::PartRow { at, before: Some(Box::new(prj.parts[at].clone())), after: None })
                    }
                    _ => {
                        let at = rng.below(n);
                        (prj.parts[at] != part).then(|| TypedOp::PartRow { at, before: Some(Box::new(prj.parts[at].clone())), after: Some(Box::new(part)) })
                    }
                }
            }
            11 => {
                let mut xref = prj.xref.clone();
                xref.prefix = format!("/{}", rng.below(5));
                (xref != prj.xref).then(|| TypedOp::SetField { before: std::sync::Arc::new(FieldValue::xref(prj.xref.clone())), after: std::sync::Arc::new(FieldValue::xref(xref)) })
            }
            _ => {
                let id = some(rng);
                find(prj, id).and_then(|(at, o)| match o {
                    Object::Text(t) => Some(TypedOp::Update { object: id, page: at.parent, before: Object::Text(t.clone()), after: Object::Text(Box::new(TextItem { text: "changed".into(), ..*t })) }),
                    _ => None,
                })
            }
        };
        // An op that sets what is there already changes nothing: not a case for this test.
        let last_page = |o: &TypedOp| matches!(o, TypedOp::Delete { object: Object::Page(_), .. }) && prj.pages.len() < 2;
        if let Some(op) = op.filter(|o| !matches!(o, TypedOp::SetProp { before, after, .. } if before == after) && !matches!(o, TypedOp::Update { before, after, .. } if before == after) && !last_page(o)) {
            return op;
        }
    }
}

#[test]
fn every_op_has_an_inverse_that_restores_the_project() {
    for seed in 1..40u64 {
        let mut prj = project(seed);
        let mut rng = Rng(seed * 7919);
        for _ in 0..30 {
            let op = random_op(&mut prj, &mut rng);
            let before = prj.clone();
            op.apply(&mut prj).unwrap_or_else(|e| panic!("seed {seed}: {op:?}: {e}"));
            assert_ne!(prj, before, "seed {seed}: {op:?} changed nothing");
            op.inverse().apply(&mut prj).unwrap();
            assert_eq!(prj, before, "seed {seed}: inverse of {op:?}");
            // Take the step for real, so that the next ops see more states.
            op.apply(&mut prj).unwrap();
        }
    }
}

#[test]
fn a_deleted_object_comes_back_under_its_id() {
    let mut prj = project(3);
    let id = prj.pages[0].symbols[1].id;
    let del = TypedOp::delete(&prj, id).unwrap();
    del.apply(&mut prj).unwrap();
    assert!(find(&prj, id).is_none());
    del.inverse().apply(&mut prj).unwrap();
    assert_eq!(prj.pages[0].symbols[1].id, id);
}

#[test]
fn ops_refuse_what_does_not_fit_and_change_nothing() {
    let mut prj = project(5);
    let before = prj.clone();
    let sym = prj.pages[0].symbols[0].id;
    let set = TypedOp::set(&prj, sym, PropRef::SymbolTag, Value::Text("-A".into())).unwrap();
    // Somebody else changed the tag meanwhile.
    prj.pages[0].symbols[0].tag = "-B".into();
    assert!(matches!(set.apply(&mut prj), Err(EngineError::Stale(_))));
    prj.pages[0].symbols[0].tag = before.pages[0].symbols[0].tag.clone();
    let wrong = TypedOp::SetProp { object: sym, page: prj.pages[0].id, prop: PropRef::SymbolRot, before: Value::Quarters(0), after: Value::Flag(true) };
    assert!(matches!(wrong.apply(&mut prj), Err(EngineError::Invalid(_))));
    let again = TypedOp::Create { at: Place { parent: prj.pages[1].id, index: 0 }, object: find(&prj, sym).unwrap().1 };
    assert!(matches!(again.apply(&mut prj), Err(EngineError::Invalid(_))));
    let nowhere = TypedOp::Create { at: Place { parent: 999_999, index: 0 }, object: Object::Text(Box::new(TextItem { id: 777, ..Default::default() })) };
    assert_eq!(nowhere.apply(&mut prj), Err(EngineError::Missing(999_999)));
    assert_eq!(prj, before);
}

#[test]
fn page_ops_turn_a_page_into_another_and_reorder() {
    let prj = project(9);
    let mut after = prj.pages[0].clone();
    let gone = after.symbols.remove(1).id;
    after.texts.push(TextItem { id: 4242, ..Default::default() });
    after.symbols[0].pos = p(500.0, 5.0);
    after.symbols[0].size = Some(p(1.0, 1.0));
    let ops = page_ops(&prj.pages[0], &after).unwrap();
    assert!(ops.iter().any(|o| matches!(o, TypedOp::Delete { object, .. } if object.id() == gone)));
    assert!(ops.iter().any(|o| matches!(o, TypedOp::Create { object, .. } if object.id() == 4242)));
    // A field without a property reference makes the symbol an `Update`.
    assert!(ops.iter().any(|o| matches!(o, TypedOp::Update { .. })));
    let mut done = prj.clone();
    ops.iter().for_each(|o| o.apply(&mut done).unwrap());
    assert_eq!(done.pages[0], after);
    // Another order of the same objects is a reorder.
    let mut swapped = prj.pages[0].clone();
    swapped.symbols.swap(0, 1);
    let ops = page_ops(&prj.pages[0], &swapped).unwrap();
    assert!(matches!(ops[..], [TypedOp::Reorder { .. }]), "{ops:?}");
    let mut done = prj.clone();
    ops.iter().for_each(|o| o.apply(&mut done).unwrap());
    assert_eq!(done.pages[0], swapped);
    // Ids that repeat cannot be told apart.
    let mut twins = prj.pages[0].clone();
    twins.symbols.push(twins.symbols[0].clone());
    assert!(page_ops(&prj.pages[0], &twins).is_none());
}

#[test]
fn ops_serialise_by_name_and_read_back() {
    // Pins the names: a log written by this version has to be read by later ones.
    let ops = [
        TypedOp::Create { at: Place { parent: 1, index: 2 }, object: Object::Text(Box::new(TextItem { id: 5, ..Default::default() })) },
        TypedOp::Delete { at: Place { parent: PROJECT, index: 0 }, object: Object::Page(Box::default()) },
        TypedOp::SetProp { object: 3, page: 1, prop: PropRef::SymbolPos, before: Value::Pos(p(1.0, 2.0)), after: Value::Pos(p(3.0, 4.0)) },
        TypedOp::Move { object: 3, from: Place { parent: 1, index: 0 }, to: Place { parent: 2, index: 0 } },
        TypedOp::Reorder { object: 3, parent: 1, from: 0, to: 2 },
        TypedOp::Update { object: 5, page: 1, before: Object::Text(Box::default()), after: Object::Text(Box::default()) },
        TypedOp::Device { tag: "-K1".into(), before: None, after: Some(Box::default()) },
        TypedOp::PartRow { at: 0, before: None, after: Some(Box::default()) },
        TypedOp::SetField { before: std::sync::Arc::new(FieldValue::wire_colors(false)), after: std::sync::Arc::new(FieldValue::wire_colors(true)) },
    ];
    let names: Vec<String> = ops.iter().map(|o| serde_json::to_value(o).unwrap().as_object().unwrap().keys().next().unwrap().clone()).collect();
    assert_eq!(names, ["create", "delete", "set_prop", "move", "reorder", "update", "device", "part_row", "set_field"]);
    let json = serde_json::to_value(&ops[2]).unwrap();
    assert_eq!(json["set_prop"]["prop"], "symbol_pos");
    assert!(json["set_prop"]["before"].get("pos").is_some());
    for op in ops {
        let back: TypedOp = serde_json::from_value(serde_json::to_value(&op).unwrap()).unwrap();
        assert_eq!(back, op);
    }
    let op = Op::Typed(TypedOp::Reorder { object: 3, parent: 1, from: 0, to: 2 });
    assert_eq!(serde_json::from_str::<Op>(&serde_json::to_string(&op).unwrap()).unwrap(), op);
}

#[test]
fn a_page_with_ids_of_another_page_is_refused() {
    let mut prj = project(3);
    let before = prj.clone();
    let mut page = prj.pages[0].clone();
    page.id = 888_888;
    let create = TypedOp::Create { at: Place { parent: PROJECT, index: 0 }, object: Object::Page(Box::new(page)) };
    assert!(matches!(create.apply(&mut prj), Err(EngineError::Invalid(_))));
    assert_eq!(prj, before);
}
