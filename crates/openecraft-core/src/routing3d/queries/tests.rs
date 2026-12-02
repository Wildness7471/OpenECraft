use super::*;
use crate::netlist::{Connection, NetQueries, Netlist};
use crate::sample::EXAMPLES;

fn inputs(prj: &Project) -> (Vec<RoutedWire>, Vec<Connection>, Netlist) {
    let mut q = NetQueries::default();
    q.sync(prj);
    let (nl, open) = q.netlists(prj);
    let conns = q.connections(prj, &nl, &open);
    let (wiring, _) = panel::virtual_wiring(prj, &conns);
    (wiring, conns, open)
}

/// The routing by components and by the router on the whole project, with the wires.
fn both(prj: &Project, queries: &mut RouteQueries) -> ((Routing, Vec<RoutedWire>), (Routing, Vec<RoutedWire>)) {
    let (wiring, conns, open) = inputs(prj);
    let jobs = super::super::jobs(prj, &wiring, &conns, &open);
    let mut old = wiring.clone();
    let oracle = super::super::route_straight_out(prj, &mut old, jobs.clone(), &|_, _| {}, crate::parallel::threads().min(ROUTING_THREADS));
    let mut new = wiring;
    let routing = queries.routing(prj, &mut new, jobs, &|_, _| {});
    ((routing, new), (oracle, old))
}

fn jobs_of(prj: &Project) -> Vec<Job> {
    let (w, c, o) = inputs(prj);
    super::super::jobs(prj, &w, &c, &o)
}

/// The project with the devices of its smallest group of routes moved to an enclosure
/// of their own outside every room, so that it has one more component.
fn split(prj: &Project) -> Project {
    let mut parent: BTreeMap<u64, u64> = BTreeMap::new();
    fn root(p: &mut BTreeMap<u64, u64>, x: u64) -> u64 {
        let q = *p.entry(x).or_insert(x);
        if q == x {
            return x;
        }
        let r = root(p, q);
        p.insert(x, r);
        r
    }
    for j in &jobs_of(prj) {
        let ids: Vec<u64> = j.ends.iter().filter_map(|e| e.item).collect();
        for id in &ids {
            let (a, b) = (root(&mut parent, ids[0]), root(&mut parent, *id));
            parent.insert(a.max(b), a.min(b));
        }
    }
    let mut groups: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for k in parent.keys().copied().collect::<Vec<_>>() {
        groups.entry(root(&mut parent, k)).or_default().push(k);
    }
    let smallest = groups.into_values().min_by_key(|g| g.len()).expect("a project with routes");
    let mut prj = prj.clone();
    let from = prj.layout.enclosures.iter().position(|e| e.items.iter().any(|i| smallest.contains(&i.id))).unwrap();
    let mut other = prj.layout.enclosures[from].clone();
    (other.id, other.name, other.bayed_to, other.room) = (prj.new_id(), "+SPLIT".into(), 0, 0);
    other.items.clear();
    let items = std::mem::take(&mut prj.layout.enclosures[from].items);
    let (moved, kept): (Vec<_>, Vec<_>) = items.into_iter().partition(|i| smallest.contains(&i.id));
    prj.layout.enclosures[from].items = kept;
    other.items = moved;
    prj.layout.enclosures.push(other);
    prj
}

fn components_of(prj: &Project) -> usize {
    let jobs = jobs_of(prj);
    components(prj, &jobs).0.into_iter().collect::<BTreeSet<_>>().len()
}

/// A routing as a set of what it holds, bundles by the keys of their items.
fn canon(r: &Routing) -> Vec<String> {
    let mut out: Vec<String> = r.items.iter().map(|i| format!("{i:?}")).collect();
    out.extend(r.bundles.iter().map(|b| format!("bundle {:?} {:?} {:?}", b.items.iter().map(|&i| &r.items[i].key).collect::<Vec<_>>(), b.points, b.ties)));
    out.extend(r.branches.iter().map(|b| format!("branch {:?} {:?}", b.at, b.bundles.iter().map(|&i| &r.bundles[i].points).collect::<Vec<_>>())));
    out.extend(r.shields.iter().map(|s| format!("{s:?}")));
    out.extend(r.paths.iter().map(|p| format!("{p:?}")));
    out.extend(r.changes.iter().map(|c| format!("{c:?}")));
    out.extend(r.problems.iter().map(|p| format!("problem {p:?}")));
    out[r.items.len()..].sort();
    out
}

/// Asserts equality, naming what differs first.
fn same(a: &Routing, b: &Routing, what: &str) {
    assert_eq!(a.items.len(), b.items.len(), "{what}: items");
    for (x0, y0) in a.items.iter().zip(&b.items) {
        let (x, y) = (format!("{x0:?}"), format!("{y0:?}"));
        assert!(x == y || x0.key != y0.key || x0.status == y0.status || { eprintln!("STATUS {} {:?} / {:?}", x0.key, x0.status, y0.status); false });
        let at = x.chars().zip(y.chars()).position(|(p, q)| p != q).unwrap_or(0);
        assert!(x == y, "{what}: item differs at {at}: {} / {}", &x[at.saturating_sub(150)..(at + 100).min(x.len())], &y[at.saturating_sub(150)..(at + 100).min(y.len())]);
    }
    assert_eq!(canon(a), canon(b), "{what}");
    assert!(a == b, "{what}: same content, other order");
}

#[test]
fn the_components_route_as_the_router_does_on_the_samples() {
    let mut routed = 0;
    for e in EXAMPLES.iter() {
        let prj = (e.build)();
        if jobs_of(&prj).is_empty() {
            continue;
        }
        routed += 1;
        let (new, old) = both(&prj, &mut RouteQueries::default());
        same(&new.0, &old.0, e.key);
        assert!(new.1 == old.1, "{}: wires", e.key);
    }
    assert!(routed >= 8, "samples with 3D routes: {routed}");
}

#[test]
fn several_components_route_as_the_router_does() {
    let prj = split(&crate::sample::example("industrial_main_distribution").unwrap());
    assert_eq!(components_of(&prj), 2);
    let (new, old) = both(&prj, &mut RouteQueries::default());
    assert!(new.1 == old.1, "wires");
    assert!(new.0.items == old.0.items);
    assert!(canon(&new.0) == canon(&old.0));
}

#[test]
fn moving_a_part_routes_its_component_only() {
    let prj = split(&crate::sample::example("industrial_main_distribution").unwrap());
    let mut q = RouteQueries::default();
    let first = both(&prj, &mut q).0;
    assert_eq!(q.recomputed("routing_component"), 2);
    // The same project again: nothing runs.
    assert!(both(&prj, &mut q).0 == first);
    assert_eq!(q.recomputed("routing_component"), 2);
    // A device of the split enclosure moves: it alone is routed again.
    let jobs = jobs_of(&prj);
    let mut moved = prj.clone();
    let split_at = moved.layout.enclosures.len() - 1;
    let id = moved.layout.enclosures[split_at].items.iter().find(|i| jobs.iter().any(|j| j.ends.iter().any(|e| e.item == Some(i.id)))).unwrap().id;
    moved.layout.enclosures[split_at].items.iter_mut().find(|i| i.id == id).unwrap().x += 40.0;
    let after = both(&moved, &mut q);
    assert_eq!(q.recomputed("routing_component"), 3);
    same(&after.0 .0, &after.1 .0, "moved");
    // And the other enclosure: only its component again.
    let mut moved = moved;
    let id = moved.layout.enclosures[0].items.iter().find(|i| jobs.iter().any(|j| j.ends.iter().any(|e| e.item == Some(i.id)))).unwrap().id;
    moved.layout.enclosures[0].items.iter_mut().find(|i| i.id == id).unwrap().x += 40.0;
    both(&moved, &mut q);
    assert_eq!(q.recomputed("routing_component"), 4);
}

#[test]
fn a_route_that_stays_as_it_is_stops_what_reads_its_length() {
    let prj = crate::sample::example("industrial_main_distribution").unwrap();
    let mut q = RouteQueries::default();
    both(&prj, &mut q);
    let keys: Vec<String> = jobs_of(&prj).into_iter().map(|j| j.key).collect();
    let before: Vec<_> = keys.iter().map(|k| (q.route(k), q.route_length(k))).collect();
    let (routes, lengths) = (q.recomputed("route"), q.recomputed("route_length"));
    assert_eq!((routes, lengths), (keys.len(), keys.len()));
    // The device the last route ends at moves: the routes before it stay as they were.
    let last = jobs_of(&prj).pop().unwrap();
    let id = last.ends.iter().find_map(|e| e.item).unwrap();
    let mut moved = prj.clone();
    let it = moved.layout.enclosures.iter_mut().flat_map(|e| &mut e.items).find(|i| i.id == id).unwrap();
    it.x += 40.0;
    both(&moved, &mut q);
    assert_eq!(q.recomputed("routing_component"), 2);
    let after: Vec<_> = keys.iter().map(|k| (q.route(k), q.route_length(k))).collect();
    let changed = before.iter().zip(&after).filter(|(b, a)| b.0 != a.0).count();
    assert!(changed >= 1 && changed < keys.len(), "{changed} of {} routes changed", keys.len());
    assert_eq!(q.recomputed("route") - routes, keys.len(), "every route reads its component");
    assert_eq!(q.recomputed("route_length") - lengths, changed, "the lengths of the routes that did not change are not read again");
}

#[test]
fn the_routing_is_the_same_on_every_build() {
    let mut prj = crate::sample::example("building_services").unwrap();
    let (wiring, conns, open) = inputs(&prj);
    let jobs = super::super::jobs(&prj, &wiring, &conns, &open);
    let run = |prj: &Project, jobs: Vec<Job>| {
        let mut w = wiring.clone();
        (RouteQueries::default().routing(prj, &mut w, jobs, &|_, _| {}), w)
    };
    let first = run(&prj, jobs.clone());
    assert!(run(&prj, jobs.clone()) == first, "repeated");
    // The cables and the order of the jobs listed the other way round.
    prj.cables.reverse();
    let reversed = super::super::jobs(&prj, &wiring, &conns, &open);
    assert!(reversed == jobs, "the jobs come in the order of their keys");
    assert!(run(&prj, reversed) == first, "reordered");
}


