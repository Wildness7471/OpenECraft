use super::*;

fn part(n: &str) -> Part {
    Part { number: n.into(), ..Default::default() }
}

fn roundtrip(before: &Project, after: &Project) -> Vec<TypedOp> {
    let ops = table_ops(before, after);
    let mut p = before.clone();
    for op in &ops {
        op.apply(&mut p).unwrap();
    }
    assert_eq!(p, *after);
    for op in ops.iter().rev() {
        op.inverse().apply(&mut p).unwrap();
    }
    assert_eq!(p, *before);
    ops
}

#[test]
fn device_rows_and_parts_round_trip() {
    let mut a = Project { parts: vec![part("A"), part("B"), part("C")], ..Default::default() };
    a.devices.insert("K1".into(), DeviceData { description: "x".into(), ..Default::default() });
    a.devices.insert("K2".into(), DeviceData::default());
    let mut b = a.clone();
    b.devices.remove("K2");
    b.devices.get_mut("K1").unwrap().description = "y".into();
    b.devices.insert("K3".into(), DeviceData::default());
    b.parts = vec![part("A"), part("D"), part("E"), part("C"), part("F")];
    let ops = roundtrip(&a, &b);
    assert_eq!(ops.iter().filter(|o| matches!(o, TypedOp::Device { .. })).count(), 3);
    roundtrip(&b, &a);
    assert!(table_ops(&a, &a).is_empty());
}

#[test]
fn stale_rows_are_refused() {
    let mut p = Project::default();
    let op = TypedOp::Device { tag: "K1".into(), before: Some(Box::default()), after: None };
    assert!(op.apply(&mut p).is_err());
    let op = TypedOp::PartRow { at: 0, before: Some(Box::new(part("A"))), after: None };
    assert!(op.apply(&mut p).is_err());
}
