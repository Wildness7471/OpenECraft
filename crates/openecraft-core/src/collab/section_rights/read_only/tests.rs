use super::super::tests::{plant, section, A, A2, B};
use super::*;
use crate::forms::ReportRoot;
use crate::model::panel::{Enclosure, PanelItem};
use crate::model::Wire;
use crate::netlist::Netlist;
use crate::tables;
use openecraft_parts::access::Entry;

/// The plant with a wire of the cable `-W1` and one without a cable on page 9, which is outside "Cabinet A": `-W1` lies
/// between a device inside and one outside. `-K5` is placed nowhere; `-K1` and `-K9` are in the panel layout and have the
/// same part.
fn wired() -> Project {
    let mut prj = plant();
    prj.pages[2].wires = vec![Wire { id: 95, cable: "-W1".into(), ..Default::default() }, Wire { id: 96, ..Default::default() }];
    prj.devices.insert("-K5".into(), Default::default());
    prj.parts.push(crate::parts::Part { number: "R1".into(), ..Default::default() });
    for tag in ["-K1", "-K9"] {
        prj.devices.get_mut(tag).unwrap().parts.push(crate::parts::PartRef { number: "R1".into(), count: 1, ..Default::default() });
    }
    let item = |id: u64, tag: &str| PanelItem { id, tag: tag.into(), ..Default::default() };
    prj.layout.enclosures.push(Enclosure { id: 200, name: "A1".into(), items: vec![item(201, "-K1"), item(202, "-K9")], ..Default::default() });
    prj.normalize();
    prj.sync_device_ids();
    prj
}

fn held_by(prj: &mut Project, branch: &str, section: &str) {
    let limit = held::take(prj, branch, section).unwrap();
    held::hold(&mut prj.subprojects, limit);
}

/// The branch `a` of `prj` limited to "Cabinet A".
fn on_branch(mut prj: Project) -> Project {
    prj.subprojects.limit = Some(held::take(&prj, "a", "Cabinet A").unwrap());
    prj
}

/// The items of page `page` nothing of which may change.
fn shut(found: &ReadOnly, prj: &Project, page: usize) -> Vec<u64> {
    let p = &prj.pages[page];
    let ids = p.symbols.iter().map(|s| s.id).chain(p.wires.iter().map(|w| w.id)).chain(p.cable_defs.iter().map(|d| d.id));
    ids.filter(|id| found.item(p, *id).is_some()).collect()
}

fn texts(found: &ReadOnly, prj: &Project) -> Vec<u64> {
    prj.pages.iter().flat_map(|p| p.symbols.iter().filter(|s| found.texts(p.id, s).is_some())).map(|s| s.id).collect()
}

/// The answers are those of the guard: an edit of each kind is made and judged.
fn agrees(prj: &Project, found: &ReadOnly, refused: impl Fn(&Project) -> bool) {
    let check = |what: String, told: bool, edit: &dyn Fn(&mut Project)| {
        let mut next = prj.clone();
        edit(&mut next);
        next.sync_device_ids();
        assert_eq!(told, refused(&next), "{what}");
    };
    for (i, p) in prj.pages.iter().enumerate() {
        check(format!("draw on {}", p.id), found.page(p.id).is_some(), &|n| n.pages[i].wires.push(Wire { id: 9000, ..Default::default() }));
        // Told ahead only for what is on the page: that a device would leave the section with it the guard finds later.
        if found.keeps(p.id) {
            check(format!("delete {}", p.id), true, &|n| {
                n.pages.remove(i);
            });
        }
        for (k, s) in p.symbols.iter().enumerate() {
            check(format!("text of {}", s.id), found.texts(p.id, s).is_some(), &|n| n.pages[i].symbols[k].function_text = "new".into());
            check(format!("move {}", s.id), found.page(p.id).is_some(), &|n| n.pages[i].symbols[k].rot = 1);
        }
    }
    for tag in prj.device_tags() {
        check(format!("rename {tag}"), found.name(tag).is_some(), &|n| crate::ops::rename_device(n, tag, "-X77"));
    }
    for tag in prj.devices.keys() {
        check(format!("data of {tag}"), found.device(tag).is_some(), &|n| n.devices.get_mut(tag).unwrap().description = "new".into());
    }
    // Refused wherever it is drawn: a page may also decide the section of a device without a symbol or of a cable.
    let everywhere = |what: String, told: bool, edit: &dyn Fn(&mut Page)| {
        let refused_on = |p: &Page| {
            let mut next = prj.clone();
            next.pages.iter_mut().filter(|q| q.id == p.id).for_each(edit);
            next.sync_device_ids();
            refused(&next)
        };
        let mut open = prj.pages.iter().filter(|p| found.page(p.id).is_none()).peekable();
        if open.peek().is_some() {
            assert_eq!(told, open.all(refused_on), "{what}");
        }
    };
    for tag in prj.device_tags() {
        everywhere(format!("place {tag}"), found.symbols(tag).is_some(), &|p| p.symbols.push(SymbolInst { id: 9000, sym: "no".into(), tag: tag.into(), ..Default::default() }));
    }
    for c in &prj.cables {
        everywhere(format!("draw {}", c.tag), found.lines(&c.tag).is_some(), &|p| p.cable_defs.push(crate::model::CableDef { id: 9000, cable: c.tag.clone(), ..Default::default() }));
        check(format!("rename {}", c.tag), found.cable_name(&c.tag).is_some(), &|n| _ = crate::ops::rename_project_cable(n, c.id, "-W77").unwrap());
    }
    // Whatever the items of the layout are of, and whoever uses a part.
    check("the layout".into(), found.layout().is_some(), &|n| n.layout.enclosures[0].items[0].x += 10.0);
    check("a part".into(), found.parts().is_some(), &|n| n.parts[0].description = "new".into());
    cells_agree(prj, found, &refused);
    for (i, c) in prj.cables.iter().enumerate() {
        check(format!("data of {}", c.tag), found.cable(&c.tag).is_some(), &|n| n.cables[i].cable_type = "new".into());
        check(format!("delete {}", c.tag), found.cable_row(&c.tag).is_some(), &|n| _ = crate::ops::remove_cable(n, i));
        check(format!("part of {}", c.tag), found.cable_part(&c.tag).is_some(), &|n| {
            n.cables[i].part = "P2".into();
            crate::ops::retarget_cable_part_references(n, &c.tag, &c.part, "P2");
        });
    }
}

/// Every cell of the tables of devices, cables, pages and parts: set and judged.
fn cells_agree(prj: &Project, found: &ReadOnly, refused: &impl Fn(&Project) -> bool) {
    let (nl, open) = (Netlist::build(prj, true), Netlist::build(prj, false));
    let units = tables::ViewUnits::new();
    for kind in [TableKind::Devices, TableKind::Cables, TableKind::Pages, TableKind::Parts] {
        let rows = tables::rows_in(prj, &nl, &open, kind, &units);
        assert!(!rows.is_empty(), "{kind:?}");
        let editable = kind.columns().iter().map(|c| c.editable).chain(tables::property_columns(prj, kind, &units).into_iter().map(|c| c.editable));
        for (column, _) in editable.enumerate().filter(|(_, editable)| *editable) {
            for row in &rows {
                let value = if matches!((kind, column), (TableKind::Cables, 4) | (TableKind::Parts, 5)) { "7" } else if kind == TableKind::Parts && column == 6 { "24 V" } else if kind == TableKind::Parts { "7 A" } else { "-Z7" };
                let mut next = prj.clone();
                assert_eq!(tables::set_cell(&mut next, &open, kind, &row.key, column, value, &units), Ok(true), "{kind:?} {} {column}", row.key);
                next.sync_device_ids();
                assert_eq!(found.cell(prj, kind, row, column).is_some(), refused(&next), "{kind:?} {} {column}", row.key);
            }
        }
    }
}

#[test]
fn a_branch_shows_what_is_outside_its_section() {
    let prj = on_branch(wired());
    let found = held::read_only(&prj);
    assert_eq!((found.page(A), found.page(A2)), (None, None));
    let why = found.page(B).unwrap();
    assert!(why.contains('9') && why.contains("Cabinet A") && why.contains("branch"), "{why}");
    assert!(found.keeps(B) && !found.keeps(A2));
    // The contact of -K1 on page 9 keeps its texts, the wire of -W1 its cable; the rest of the page is closed.
    assert_eq!(shut(&found, &prj, 2), [91, 96, 94]);
    // A contact of the outside device on a page of the section: its texts may change there, its device not.
    assert_eq!(texts(&found, &prj), [91]);
    assert!(found.data_of(&prj.pages[0].symbols[1]).unwrap().contains("-K9"));
    agrees(&prj, &found, |next| held::refused(&prj, next, "edit").is_some());
}

#[test]
fn the_project_shows_what_branches_hold_until_they_give_it_back() {
    let mut prj = wired();
    assert_eq!(held::read_only(&prj), ReadOnly::default());
    prj.forms.view_defs.push(section("K9", ReportRoot::Device, "device.tag = \"-K9\""));
    held_by(&mut prj, "a", "Cabinet A");
    held_by(&mut prj, "b", "K9");
    let found = held::read_only(&prj);
    // Each reason names the one section and branch that holds the object.
    assert!(found.page(A).unwrap().contains("Cabinet A (a)") && !found.page(A).unwrap().contains("K9 (b)"));
    assert!(found.device("-K9").unwrap().contains("K9 (b)"));
    assert_eq!(found.page(B), None, "devices held on it do not close a page");
    assert!(found.keeps(B), "but it cannot be deleted with them");
    assert_eq!(texts(&found, &prj), [11, 12, 13, 91, 92]);
    agrees(&prj, &found, |next| held::refused(&prj, next, "edit").is_some());

    held::release(&mut prj.subprojects, "b");
    let found = held::read_only(&prj);
    assert_eq!(texts(&found, &prj), [11, 13, 92], "-K9 is the project's again, on the held page too");
    assert_eq!(shut(&found, &prj, 0), [11, 13, 14]);
    agrees(&prj, &found, |next| held::refused(&prj, next, "edit").is_some());
    held::release(&mut prj.subprojects, "a");
    assert_eq!(held::read_only(&prj), ReadOnly::default());
}

#[test]
fn rights_on_a_section_show_what_the_server_refuses() {
    let prj = wired();
    let of = |entries: &[(&str, &[ProjectRight])]| {
        let entries = entries.iter().map(|(scope, rights)| Entry { scope: scope.to_string(), rights: rights.iter().copied().collect(), deny: false }).collect();
        SectionRights::of(&Access { entries }, "Plant").unwrap()
    };
    let agrees = |rights: &SectionRights| {
        let found = rights.read_only(&prj);
        agrees(&prj, &found, |next| rights.admit(&prj, &mut next.clone()).is_err());
        found
    };
    let (pages, data) = (ProjectRight::EditPages, ProjectRight::EditProject);
    let found = agrees(&of(&[("Plant/Cabinet A", &[pages, data])]));
    assert!(found.page(B).unwrap().contains("Cabinet A") && found.page(A).is_none());
    assert!(found.keeps(B) && !found.keeps(A2));
    assert_eq!(shut(&found, &prj, 2), [91, 96, 94]);
    // The data of the whole project beside the pages of a section: the devices drawn outside stay editable.
    let found = agrees(&of(&[("Plant", &[data]), ("Plant/Cabinet A", &[pages])]));
    assert!(found.page(B).is_some() && found.device("-K9").is_none());
    assert_eq!(shut(&found, &prj, 2), Vec::<u64>::new());
    let whole = of(&[("Plant", &[pages, data]), ("Plant/Cabinet A", &[pages])]);
    assert_eq!(whole.read_only(&prj), ReadOnly::default());
    // Told to the editor as they are.
    let told = serde_json::to_string(&whole).unwrap();
    assert_eq!(serde_json::from_str::<SectionRights>(&told).unwrap(), whole);
}

#[test]
fn a_device_without_data_is_renamed_with_the_right_on_its_pages() {
    let mut prj = wired();
    ["-K1", "-K9"].iter().for_each(|tag| _ = prj.devices.remove(*tag));
    let placed = prj.clone();
    prj.layout.enclosures[0].items.iter_mut().for_each(|i| i.set_tag(""));
    let judged = |prj: &Project, pages: Option<&str>, data: Option<&str>| {
        let of = |s: Option<&str>| s.map(|s| if s.is_empty() { vec![] } else { vec![s.to_string()] });
        let rights = SectionRights { pages: of(pages), data: of(data), review: true };
        let found = rights.read_only(prj);
        agrees(prj, &found, |next| rights.admit(prj, &mut next.clone()).is_err());
        ["-K1", "-K2", "-K9"].map(|tag| found.name(tag).is_some())
    };
    let kept = |pages: Option<&str>, data: Option<&str>| judged(&prj, pages, data);
    // -K2 has data, which needs the other right.
    assert_eq!(kept(Some("Cabinet A"), Some("")), [false, true, true]);
    assert_eq!(kept(None, Some("Cabinet A")), [false; 3]);
    // The symbols are of the pages, whatever right there is on the data.
    assert_eq!(kept(Some("Cabinet A"), None), [false, false, true]);
    // An item in the panel layout is renamed with a device both rights hold, else it needs the right on the layout.
    assert_eq!(judged(&placed, Some("Cabinet A"), Some("")), [true, true, true]);
    assert_eq!(judged(&placed, None, Some("Cabinet A")), [false, false, true]);
}

#[test]
fn a_cable_drawn_or_named_elsewhere_is_not_deleted_and_keeps_its_part() {
    use crate::model::plc_hw::BusConnection;
    let judged = |prj: &Project, pages: Option<&str>, data: Option<&str>| {
        let of = |s: Option<&str>| s.map(|s| if s.is_empty() { vec![] } else { vec![s.to_string()] });
        let rights = SectionRights { pages: of(pages), data: of(data), review: true };
        let found = rights.read_only(prj);
        agrees(prj, &found, |next| rights.admit(prj, &mut next.clone()).is_err());
        [found.cable_name("-W1"), found.cable_row("-W1"), found.cable_part("-W1")].map(|why| why.is_some())
    };
    // -W1 belongs to the section; its wire on page 9 would lose it.
    let mut inside = wired();
    inside.pages[2].wires.remove(0);
    for (prj, kept) in [(wired(), true), (inside.clone(), false)] {
        let prj = on_branch(prj);
        let found = held::read_only(&prj);
        assert_eq!((found.cable("-W1"), found.cable_row("-W1").is_some()), (None, kept));
        agrees(&prj, &found, |next| held::refused(&prj, next, "edit").is_some());
    }
    // A bus connection is data of the whole project.
    let mut bus = inside;
    bus.plc.connections.push(BusConnection { cable: "-W1".into(), ..Default::default() });
    assert_eq!(judged(&bus, Some("Cabinet A"), Some("Cabinet A")), [true, true, false]);
    assert_eq!(judged(&bus, None, Some("")), [true; 3]);
    assert_eq!(judged(&bus, None, None), [false; 3]);
    // So are the field routes and the harnesses; a harness keeps the cable by its id, whatever its name.
    let mut field = bus.clone();
    field.plc.connections.clear();
    field.field.routes.push(crate::model::field::RouteDef { cable: "-W1".into(), ..Default::default() });
    assert_eq!(judged(&field, Some("Cabinet A"), Some("Cabinet A")), [true, true, false]);
    let mut harness = bus.clone();
    harness.plc.connections.clear();
    let line = harness.cables.iter().find(|c| c.tag == "-W1").unwrap().id;
    harness.harnesses.push(crate::model::harness::Harness { lines: vec![line], ..Default::default() });
    assert_eq!(judged(&harness, Some("Cabinet A"), Some("Cabinet A")), [false, true, false]);
    // A symbol of -W9 on page 9 names its part, which the right on the data alone does not change.
    let mut part = wired();
    let mut s = SymbolInst { id: 97, sym: "coil".into(), tag: "-W9".into(), ..Default::default() };
    s.values.set_cable("-W9");
    s.values.insert("function.part_number".into(), "P1".into());
    part.pages[2].symbols.push(s);
    part.cables.iter_mut().find(|c| c.tag == "-W9").unwrap().part = "P1".into();
    // -W8 is there as a symbol alone.
    part.cables.push(crate::model::Cable { id: 98, tag: "-W8".into(), ..Default::default() });
    let mut s = SymbolInst { id: 99, sym: "coil".into(), tag: "-W8".into(), ..Default::default() };
    s.values.set_cable("-W8");
    part.pages[2].symbols.push(s);
    let rights = SectionRights { pages: Some(vec!["Cabinet A".into()]), data: None, review: true };
    let found = rights.read_only(&part);
    assert!(found.cable("-W8").is_none() && found.cable_name("-W8").is_some() && found.cable_row("-W8").is_some());
    assert!(found.cable("-W9").is_none() && found.cable_part("-W9").unwrap().contains("Cabinet A"));
    agrees(&part, &found, |next| rights.admit(&part, &mut next.clone()).is_err());
}

#[test]
fn a_section_whose_filter_fails_shows_everything_read_only() {
    let mut prj = wired();
    prj.forms.view_defs[0].filter = "device.tag =".into();
    let rights = SectionRights { pages: Some(vec!["Cabinet A".into()]), data: None, review: true };
    let found = rights.read_only(&prj);
    assert!(found.page(A).is_some() && found.keeps(A) && found.device("-K1").is_some());
    assert_eq!(shut(&found, &prj, 2).len(), 5);
    assert!(found.texts(A, &prj.pages[0].symbols[0]).is_some());
}
