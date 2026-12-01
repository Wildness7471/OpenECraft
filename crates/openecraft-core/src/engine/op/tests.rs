use super::*;

fn edited() -> Project {
    let mut p = Project::default();
    p.info.name = "Plant".into();
    p.wire_colors = true;
    p.next_id += 5;
    p
}

#[test]
fn between_is_none_exactly_when_equal() {
    let a = Project::default();
    assert!(Patch::between(&a, &a.clone()).is_none());
    let patch = Patch::between(&a, &edited()).unwrap();
    let fields: Vec<&str> = patch.changes.iter().map(|c| c.field.as_str()).collect();
    assert_eq!(fields, ["info", "wire_colors", "next_id"]);
}

#[test]
fn every_field_is_known_and_round_trips() {
    let p = Project::default();
    for (i, f) in FIELDS.iter().enumerate() {
        assert!(!FIELDS[..i].contains(f), "{f} listed twice");
        let v = get(&p, f).unwrap();
        let mut q = p.clone();
        set(&mut q, f, &v).unwrap();
        assert_eq!(q, p, "{f}");
    }
    assert_eq!(get(&p, "id_floor"), Err(EngineError::UnknownField("id_floor".into())));
    assert_eq!(get(&p, "symbol_cache"), Err(EngineError::UnknownField("symbol_cache".into())));
}

#[test]
fn legacy_op_applies_and_inverts() {
    let a = Project::default();
    let b = edited();
    let op = Op::Legacy(Box::new(Patch::between(&a, &b).unwrap()));
    let mut p = a.clone();
    op.apply(&mut p).unwrap();
    assert_eq!(p, b);
    op.inverse().apply(&mut p).unwrap();
    assert_eq!(p, a);
}

#[test]
fn stale_and_unknown_ops_are_refused() {
    let a = Project::default();
    let op = Op::Legacy(Box::new(Patch::between(&a, &edited()).unwrap()));
    let mut other = a.clone();
    other.next_id = 99;
    assert_eq!(op.apply(&mut other), Err(EngineError::Stale("next_id".into())));
    let bad = Op::Legacy(Box::new(Patch { changes: vec![Change { field: "nope".into(), before: Value::Null, after: Value::Null }] }));
    assert_eq!(bad.apply(&mut a.clone()), Err(EngineError::UnknownField("nope".into())));
}

#[test]
fn op_serde_round_trip() {
    let op = Op::Legacy(Box::new(Patch::between(&Project::default(), &edited()).unwrap()));
    let json = serde_json::to_string(&op).unwrap();
    assert_eq!(serde_json::from_str::<Op>(&json).unwrap(), op);
}
