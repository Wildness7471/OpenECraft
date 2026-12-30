use openecraft_core::analysis::Analysis;
use openecraft_core::harness::topology::*;
// uses of the module
use openecraft_core::harness::{HarnessWire, Place};


use openecraft_core::model::Project;

use openecraft_core::harness::wires;
use openecraft_core::sample::demo_project;

fn wire(n: &str, a: &str, b: &str, length: f32) -> HarnessWire {
    HarnessWire { number: n.into(), from: (a.into(), "1".into()), to: (b.into(), n.into()), cross_section: "0.75 mm²".into(), length, ..Default::default() }
}

#[test]
fn branch_lengths_fit_the_wire_lengths() {
    let b = branch_lengths(3, &[(0, 1, 1000.0), (0, 2, 700.0), (1, 2, 900.0)]);
    assert!((b[0].0 - 400.0).abs() < 1.0 && (b[1].0 - 600.0).abs() < 1.0 && (b[2].0 - 300.0).abs() < 1.0, "{b:?}");
}

#[test]
fn a_harness_outside_the_layout_is_a_star() {
    let prj = Project::default();
    let an = Analysis::default();
    let ws = vec![wire("1", "-A1", "-B1", 1000.0), wire("2", "-A1", "-C1", 700.0), wire("3", "-B1", "-C1", 900.0)];
    let t = derive(&prj, &an, &ws);
    assert_eq!(t.source, Source::Generated);
    // Three connectors and the common node, a branch to each connector.
    assert_eq!(t.nodes.len(), 4);
    assert_eq!(t.segments.len(), 3);
    assert!(t.nodes[3].connectors.is_empty());
    let a = t.node_of("-A1").unwrap();
    let branch = t.segments.iter().find(|s| s.end == a).unwrap();
    assert!((branch.length - 400.0).abs() < 1.0, "{}", branch.length);
    // Each wire runs over two branches; its length along the topology fits.
    assert_eq!(t.routes[0].as_ref().unwrap().len(), 2);
    assert!((t.wire_length(0).unwrap() - 1000.0).abs() < 2.0);
    assert!(t.segments.iter().all(|s| s.wires.len() == 2 && s.diameter > 0.0));
}

#[test]
fn the_demo_harness_follows_the_panel_routes() {
    let prj = demo_project();
    let an = Analysis::build(&prj);
    let t = of(&prj, &an, "-WH1").unwrap();
    assert_eq!(t.source, Source::Layout);
    let ws = wires(&prj, &an, "-WH1");
    // Every connector is at a node, every wire is routed through connected segments.
    for w in &ws {
        assert!(t.node_of(&w.from.0).is_some() && t.node_of(&w.to.0).is_some());
    }
    for (i, r) in t.routes.iter().enumerate() {
        let r = r.as_ref().unwrap_or_else(|| panic!("wire {} not routed", ws[i].number));
        let mut at = t.node_of(&ws[i].from.0).unwrap();
        for &s in r {
            let seg = &t.segments[s];
            assert!(seg.start == at || seg.end == at, "wire {}: segment {} does not continue at {}", ws[i].number, seg.id, t.nodes[at].id);
            at = if seg.start == at { seg.end } else { seg.start };
        }
        assert!(t.nodes[at].connectors.contains(&ws[i].to.0), "wire {} ends at {}", ws[i].number, t.nodes[at].name);
    }
    // Shared stretches: some segment carries more than one wire, none is empty.
    assert!(t.segments.iter().any(|s| s.wires.len() > 1));
    assert!(t.segments.iter().all(|s| !s.wires.is_empty() && s.points.len() >= 2));
    // Unique ids.
    let mut ids: Vec<&str> = t.nodes.iter().map(|n| n.name.as_str()).chain(t.segments.iter().map(|s| s.name.as_str())).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), t.nodes.len() + t.segments.len());
    let (min, max) = t.bounds();
    assert!(max[0] > min[0]);
}

#[test]
fn stored_topology_is_edited_and_routed() {
    let mut prj = demo_project();
    let an = Analysis::build(&prj);
    let derived = of(&prj, &an, "-WH1").unwrap();
    assert_eq!(store(&mut prj, &an, "-WH1"), Some((derived.nodes.len(), derived.segments.len())));
    let t = of(&prj, &an, "-WH1").unwrap();
    assert_eq!(t.source, Source::Stored);
    assert_eq!(t.routes.iter().filter(|r| r.is_some()).count(), derived.routes.iter().filter(|r| r.is_some()).count());
    assert!((t.length() - derived.length()).abs() < 1.0);
    assert!(problems(&prj, &an, &prj.harnesses[0]).is_empty(), "{:?}", problems(&prj, &an, &prj.harnesses[0]));
    // A formboard length overrides the centre curve.
    prj.harnesses[0].segments[0].length = 1234.0;
    let t = of(&prj, &an, "-WH1").unwrap();
    assert_eq!(t.segments[0].length, 1234.0);
    assert!(t.segments[0].physical != 1234.0);
    assert!(clear(&mut prj, "-WH1"));
    assert!(!clear(&mut prj, "-WH1"));
    assert_eq!(of(&prj, &an, "-WH1").unwrap().source, Source::Layout);
    assert_eq!(store(&mut prj, &an, "-WH9"), None);
}

#[test]
fn problems_of_a_stored_topology() {
    let mut prj = demo_project();
    let an = Analysis::build(&prj);
    store(&mut prj, &an, "-WH1").unwrap();
    let h = &mut prj.harnesses[0];
    let connector = h.nodes.iter().find(|n| !n.connectors.is_empty()).unwrap().connectors[0].to_string();
    for n in &mut h.nodes {
        n.connectors.retain(|c| *c != connector);
    }
    h.segments[0].end = "N99".into();
    let dup = h.nodes[1].name.clone();
    h.nodes[0].name = dup.clone();
    h.nodes[2].bend_radius = 0.5;
    h.protections.push(openecraft_core::harness::Protection { id: 9001, name: "P1".into(), segment: "S99".into(), start: 0.0, end: 2.0, ..Default::default() });
    h.fixings.push(openecraft_core::harness::Fixing { id: 9002, name: "F1".into(), segment: Place::Id(h.segments[1].id), location: 0.5, ..Default::default() });
    let p = problems(&prj, &an, &prj.harnesses[0]);
    assert!(p.contains(&Problem::DuplicateId(dup)), "{p:?}");
    assert!(p.contains(&Problem::UnknownNode("S1".into(), "N99".into())), "{p:?}");
    assert!(p.contains(&Problem::UnknownSegment("P1".into(), "S99".into())));
    assert!(p.contains(&Problem::OutOfRange("P1".into())));
    assert!(p.contains(&Problem::ConnectorWithoutNode(connector)));
    assert!(p.iter().any(|x| matches!(x, Problem::BendRadius(..))), "{p:?}");
    assert!(!p.iter().any(|x| matches!(x, Problem::UnknownSegment(id, _) if id == "F1")));
}

#[test]
fn shortest_way_through_the_segments() {
    let node = |name: &str| Node { id: 0, name: name.into(), pos: [0.0; 3], connectors: Vec::new(), bend_radius: 0.0 };
    let seg = |a: usize, b: usize, l: f32| Segment { id: 0, name: String::new(), start: a, end: b, points: Vec::new(), physical: l, length: l, wires: Vec::new(), diameter: 0.0 };
    let nodes = vec![node("A"), node("B"), node("C"), node("D")];
    // A–B–D is 2 + 2, A–C–D is 1 + 1.
    let segments = vec![seg(0, 1, 2.0), seg(1, 3, 2.0), seg(0, 2, 1.0), seg(2, 3, 1.0)];
    assert_eq!(shortest(&nodes, &segments, 0, 3), Some(vec![2, 3]));
    assert_eq!(shortest(&nodes, &segments, 3, 0), Some(vec![3, 2]));
    assert_eq!(shortest(&nodes, &segments[..1], 0, 3), None);
    assert_eq!(shortest(&nodes, &segments, 1, 1), Some(vec![]));
}

#[test]
fn polylines() {
    let p = vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 10.0, 0.0]];
    assert_eq!(polyline_length(&p), 20.0);
    assert_eq!(point_at(&p, 0.75), [10.0, 5.0, 0.0]);
    assert_eq!(point_at(&p, 0.0), [0.0; 3]);
    assert_eq!(simplify(vec![[0.0; 3], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 3.0, 0.0]]), vec![[0.0; 3], [10.0, 0.0, 0.0], [10.0, 3.0, 0.0]]);
    // The cells of a stretch are the same in both directions.
    let a = cells(&[[0.0; 3], [37.0, 81.0, 5.0]], 10.0);
    let mut b = cells(&[[37.0, 81.0, 5.0], [0.0; 3]], 10.0);
    b.reverse();
    assert_eq!(a, b);
}

/// The demo project with the topology of -WH1 stored, a sleeve and a clip on one of its segments.
fn dressed() -> (Project, Analysis, u64) {
    let mut prj = demo_project();
    let an = Analysis::build(&prj);
    store(&mut prj, &an, "-WH1").unwrap();
    let segment = prj.harnesses[0].segments.last().unwrap().id;
    let h = &mut prj.harnesses[0];
    h.protections.push(openecraft_core::harness::Protection { id: 9001, name: "P1".into(), segment: Place::Id(segment), end: 1.0, ..Default::default() });
    h.fixings.push(openecraft_core::harness::Fixing { id: 9002, name: "F1".into(), segment: Place::Id(segment), location: 0.25, ..Default::default() });
    (prj, an, segment)
}

#[test]
fn storing_the_topology_again_keeps_the_ids_so_a_clip_stays_on_its_segment() {
    let (mut prj, an, segment) = dressed();
    let before = prj.harnesses[0].clone();
    let all = prj.object_ids();
    assert!(before.record_ids().all(|id| all.contains(&id)), "they are among the IDs of the project");
    // The list in another order, a name of the user, a moved branch point, a segment gone.
    let h = &mut prj.harnesses[0];
    h.segments.reverse();
    h.segments[0].name = "Door".into();
    if let Some(n) = h.nodes.iter_mut().find(|n| n.connectors.is_empty()) {
        n.pos[0] += 25.0;
    }
    let gone = h.segments.pop().filter(|s| s.id != segment).unwrap();
    store(&mut prj, &an, "-WH1").unwrap();
    let h = &prj.harnesses[0];
    let ends = |h: &openecraft_core::harness::Harness, id: u64| h.segments.iter().find(|s| s.id == id).map(|s| (s.name.clone(), s.start.clone(), s.end.clone(), s.points.clone()));
    let kept = ends(h, segment).unwrap();
    let old = ends(&before, segment).unwrap();
    assert_eq!((kept.0.as_str(), &kept.1, &kept.2, &kept.3), ("Door", &old.1, &old.2, &old.3));
    assert_eq!(h.fixings[0].segment, Place::Id(segment));
    let ids = |h: &openecraft_core::harness::Harness| h.nodes.iter().map(|n| n.id).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids(h), ids(&before), "every node is known again");
    // The one that comes back is a new segment: an ID is not given again, a name is free again.
    assert_eq!(h.segments.len(), before.segments.len());
    assert!(ends(h, gone.id).is_none());
    let mut names: Vec<&str> = h.segments.iter().map(|s| s.name.as_str()).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), h.segments.len());
    assert!(problems(&prj, &an, h).is_empty(), "{:?}", problems(&prj, &an, h));
}

#[test]
fn a_sleeve_whose_segment_is_gone_covers_nothing_and_is_reported() {
    let (mut prj, an, segment) = dressed();
    let h = &mut prj.harnesses[0];
    let name = h.segments.pop().unwrap().name;
    // Another segment gets the name: the sleeve does not move to it.
    h.segments[0].name = name;
    let t = of(&prj, &an, "-WH1").unwrap();
    let h = &prj.harnesses[0];
    assert_eq!(t.covered(&h.protections[0].segment), Vec::<usize>::new());
    assert_eq!(t.covered(&Place::Unset).len(), t.segments.len());
    assert!(problems(&prj, &an, h).contains(&Problem::UnknownSegment("P1".into(), format!("#{segment}"))));
}

#[test]
fn deriving_again_keeps_a_clip_by_the_name_of_its_segment() {
    let (mut prj, an, segment) = dressed();
    let name = prj.harnesses[0].segments.iter().find(|s| s.id == segment).unwrap().name.clone();
    assert!(clear(&mut prj, "-WH1"));
    assert_eq!(prj.harnesses[0].fixings[0].segment, name.as_str().into());
    let t = of(&prj, &an, "-WH1").unwrap();
    assert_eq!(t.segments[t.segment_index(&prj.harnesses[0].fixings[0].segment).unwrap()].name, name);
    store(&mut prj, &an, "-WH1").unwrap();
    let h = &prj.harnesses[0];
    assert_eq!(h.fixings[0].segment, Place::Id(h.segments.iter().find(|s| s.name == name).unwrap().id));
}
