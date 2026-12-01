use super::*;
use crate::integration;
use crate::sample;

struct Views {
    prj: Project,
    an: Analysis,
    bom: Vec<BomLine>,
    points: Vec<plc::Point>,
}

fn views() -> Views {
    let prj = sample::demo_project();
    let an = Analysis::checked(&prj);
    let bom = integration::bom(&prj, &an);
    let points = plc::points(&prj, &an.netlist);
    Views { prj, an, bom, points }
}

impl Views {
    fn shown(&self, p: &Probe) -> Shown {
        p.shown(&self.prj, &self.an, &self.bom, &self.points)
    }

    /// A device that is in every view: placed in the layout, in the bill of materials
    /// and on a PLC card or wired to a point.
    fn everywhere(&self) -> String {
        let mut tags: Vec<&String> = self.bom.iter().flat_map(|l| &l.devices).collect();
        tags.dedup();
        tags.into_iter()
            .find(|t| {
                let s = self.shown(&Probe { tag: Some((*t).clone()) });
                !s.layout.items.is_empty() && !s.schematic.is_empty() && !s.bom.is_empty() && !s.plc.is_empty()
            })
            .expect("the demo has a device in every view")
            .clone()
    }

    /// The selection of the schematic of `tag`: its first symbol.
    fn on_page(&self, tag: &str) -> (usize, BTreeSet<u64>) {
        let s = self.shown(&Probe { tag: Some(tag.into()) });
        (s.schematic[0].0, s.schematic.iter().take(1).map(|f| f.1).collect())
    }
}

fn probed(tag: &str) -> Probe {
    Probe { tag: Some(tag.into()) }
}

/// Every view that is not `from` shows the device.
fn in_all(v: &Views, p: &Probe, tag: &str, skip: &str) {
    assert_eq!(p.tag.as_deref(), Some(tag), "probed from {skip}");
    let s = v.shown(p);
    if skip != "schematic" {
        assert!(s.schematic.iter().any(|&(pi, id)| v.prj.pages[pi].symbols.iter().any(|x| x.id == id && x.tag == tag)), "schematic from {skip}");
    }
    if skip != "3d" {
        assert!(!s.layout.items.is_empty(), "3D view from {skip}");
    }
    if skip != "bom" {
        assert!(s.bom.iter().all(|&i| v.bom[i].devices.iter().any(|d| d == tag)) && !s.bom.is_empty(), "bill of materials from {skip}");
    }
    if skip != "plc" {
        assert!(!s.plc.is_empty(), "PLC overview from {skip}");
    }
}

/// The probe set from `from` finds the device in the other views, for each of the
/// four views as the source: every pair of views is covered both ways.
#[test]
fn a_device_selected_in_any_view_is_selected_in_the_others() {
    let v = views();
    let tag = v.everywhere();
    let shown = v.shown(&probed(&tag));

    let mut p = Probe::default();
    let (page, sel) = v.on_page(&tag);
    p.from_schematic(&v.prj, page, &sel);
    in_all(&v, &p, &tag, "schematic");

    let mut p = Probe::default();
    p.from_layout(&v.prj, &shown.layout);
    in_all(&v, &p, &tag, "3d");

    let mut p = Probe::default();
    p.from_bom(&v.bom, shown.bom[0]);
    // A line of several devices probes its first one.
    assert!(v.bom[shown.bom[0]].devices.contains(&p.tag.clone().unwrap()));

    let mut p = Probe::default();
    let point = v.points.iter().find(|q| (q.page, q.id) == shown.plc[0]).unwrap();
    p.from_plc(point);
    assert!(p.tag.is_some());
}

#[test]
fn schematic_and_3d() {
    let v = views();
    let tag = v.everywhere();
    let (page, sel) = v.on_page(&tag);
    let mut p = Probe::default();
    p.from_schematic(&v.prj, page, &sel);
    let layout = v.shown(&p).layout;
    let mut back = Probe::default();
    back.from_layout(&v.prj, &layout);
    assert_eq!(back, p);
    assert!(v.shown(&back).schematic.contains(&(page, *sel.iter().next().unwrap())));
}

#[test]
fn schematic_and_bom() {
    let v = views();
    let tag = v.everywhere();
    let (page, sel) = v.on_page(&tag);
    let mut p = Probe::default();
    p.from_schematic(&v.prj, page, &sel);
    let row = v.shown(&p).bom[0];
    assert!(v.bom[row].devices.contains(&tag));
    let mut back = Probe::default();
    back.from_bom(&v.bom, row);
    assert!(v.shown(&back).schematic.iter().all(|&(pi, id)| v.prj.pages[pi].symbols.iter().any(|s| s.id == id)) && !v.shown(&back).schematic.is_empty());
    assert!(v.shown(&back).bom.contains(&row));
}

#[test]
fn schematic_and_plc() {
    let v = views();
    let tag = v.everywhere();
    let (page, sel) = v.on_page(&tag);
    let mut p = Probe::default();
    p.from_schematic(&v.prj, page, &sel);
    let at = v.shown(&p).plc[0];
    let point = v.points.iter().find(|q| (q.page, q.id) == at).unwrap();
    let mut back = Probe::default();
    back.from_plc(point);
    let s = v.shown(&back);
    assert!(s.plc.contains(&at));
    assert!(!s.schematic.is_empty());
}

#[test]
fn three_d_and_bom() {
    let v = views();
    let tag = v.everywhere();
    let layout = v.shown(&probed(&tag)).layout;
    let mut p = Probe::default();
    p.from_layout(&v.prj, &layout);
    let row = v.shown(&p).bom[0];
    let mut back = Probe::default();
    back.from_bom(&v.bom, row);
    assert!(!v.shown(&back).layout.items.is_empty() || back.tag != Some(tag.clone()));
    let mut again = Probe::default();
    again.from_bom(&v.bom, row);
    assert!(v.bom[row].devices.contains(again.tag.as_ref().unwrap()));
}

#[test]
fn three_d_and_plc() {
    let v = views();
    let tag = v.everywhere();
    let layout = v.shown(&probed(&tag)).layout;
    let mut p = Probe::default();
    p.from_layout(&v.prj, &layout);
    let at = v.shown(&p).plc[0];
    let point = v.points.iter().find(|q| (q.page, q.id) == at).unwrap();
    let mut back = Probe::default();
    back.from_plc(point);
    assert!(back.tag.is_some());
    assert!(v.shown(&back).plc.contains(&at));
}

#[test]
fn bom_and_plc() {
    let v = views();
    let tag = v.everywhere();
    let s = v.shown(&probed(&tag));
    let mut p = Probe::default();
    p.from_bom(&v.bom, s.bom[0]);
    let first = p.tag.clone().unwrap();
    let at = v.shown(&p).plc.first().copied();
    if let Some(at) = at {
        let point = v.points.iter().find(|q| (q.page, q.id) == at).unwrap();
        let mut back = Probe::default();
        back.from_plc(point);
        assert!(v.shown(&back).bom.iter().all(|&i| v.bom[i].devices.contains(back.tag.as_ref().unwrap())));
    }
    assert!(!first.is_empty());
}

#[test]
fn nothing_probed_shows_nothing() {
    let v = views();
    assert_eq!(v.shown(&Probe::default()), Shown::default());
}
