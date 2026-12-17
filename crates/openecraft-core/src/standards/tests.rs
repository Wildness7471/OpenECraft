use super::*;
use serde_json::json;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn winner(s: &Standards, kind: &str, key: &str) -> Option<String> {
    s.resolve(kind, key).map(|i| i.standard.clone())
}

#[test]
fn every_kind_follows_the_ordered_list_down_to_general() {
    for kind in kinds() {
        let mut s = Standards::default();
        s.add_item("acme", kind, "k", json!({"from": "acme"})).unwrap();
        s.add_item("nfpa", kind, "k", json!({"from": "nfpa"})).unwrap();
        s.add_item("nfpa", kind, "only_nfpa", json!({})).unwrap();
        // No list: General, as before.
        assert_eq!(winner(&s, kind, "k"), None, "{kind}");
        s.set_order(&names(&["ACME", "nfpa", "general"])).unwrap();
        assert_eq!(s.list(kind), ["acme", "nfpa", "general"], "{kind}");
        assert_eq!(winner(&s, kind, "k").as_deref(), Some("acme"), "{kind}");
        assert_eq!(winner(&s, kind, "only_nfpa").as_deref(), Some("nfpa"), "{kind}");
        assert_eq!(winner(&s, kind, "nowhere"), None, "{kind}");
        // The list changes the answer at once.
        s.set_order(&names(&["nfpa", "acme"])).unwrap();
        assert_eq!(winner(&s, kind, "k").as_deref(), Some("nfpa"), "{kind}");
        // A standard that is not listed is not looked in.
        s.set_order(&names(&["nfpa"])).unwrap();
        assert_eq!(s.item_of("acme", kind, "k").map(|i| i.item["from"].clone()), Some(json!("acme")));
        s.remove_item("nfpa", kind, "k");
        assert_eq!(winner(&s, kind, "k"), None, "{kind}");
        // A kind with a list of its own.
        s.set_kind_order(kind, Some(&names(&["acme"]))).unwrap();
        assert_eq!(winner(&s, kind, "k").as_deref(), Some("acme"), "{kind}");
        for other in kinds().filter(|o| *o != kind) {
            assert_eq!(s.list(other), ["nfpa", "general"]);
        }
        s.set_kind_order(kind, None).unwrap();
        assert_eq!(winner(&s, kind, "k"), None, "{kind}");
    }
}

#[test]
fn general_is_always_last_and_names_are_checked() {
    let mut s = Standards::default();
    s.set_order(&names(&["general", "acme", "acme", "iec"])).unwrap();
    assert_eq!(s.list("symbol"), ["acme", "iec", "general"]);
    assert!(s.set_order(&names(&["a/b"])).is_err() && s.set_order(&names(&[""])).is_err());
    assert!(s.set_kind_order("nothing", None).is_err());
    assert!(s.add_item("general", "symbol", "k", json!({})).is_err());
    assert!(s.add_item("acme", "nothing", "k", json!({})).is_err());
    assert_eq!(s.order(), ["acme", "iec"], "a refused list changes nothing");
}

#[test]
fn a_pinned_object_stays_on_its_standard_when_the_list_changes() {
    let mut s = Standards::default();
    s.add_item("acme", "symbol", "coil", json!({})).unwrap();
    s.add_item("nfpa", "symbol", "coil", json!({})).unwrap();
    s.set_order(&names(&["acme", "nfpa"])).unwrap();
    s.pin(7, "NFPA").unwrap();
    let of = |s: &Standards, o| s.resolve_for("symbol", "coil", o).map(|i| i.standard.clone());
    assert_eq!((of(&s, Some(7)).as_deref(), of(&s, Some(8)).as_deref(), of(&s, None).as_deref()), (Some("nfpa"), Some("acme"), Some("acme")));
    s.set_order(&names(&["acme"])).unwrap();
    assert_eq!(of(&s, Some(7)).as_deref(), Some("nfpa"), "the list no longer has nfpa");
    s.set_order(&[]).unwrap();
    assert_eq!((of(&s, Some(7)).as_deref(), of(&s, Some(8))), (Some("nfpa"), None));
    // A pin to General keeps the project's own item.
    s.set_order(&names(&["acme"])).unwrap();
    s.pin(8, "general").unwrap();
    assert_eq!(of(&s, Some(8)), None);
    assert!(s.unpin(8) && !s.unpin(8));
    assert_eq!(of(&s, Some(8)).as_deref(), Some("acme"));
}

#[test]
fn items_taken_from_lower_standards_are_listed() {
    let mut s = Standards::default();
    s.add_item("acme", "symbol", "a", json!({})).unwrap();
    s.add_item("nfpa", "symbol", "a", json!({})).unwrap();
    s.add_item("nfpa", "symbol", "b", json!({})).unwrap();
    s.add_item("nfpa", "plot_frame", "f", json!({})).unwrap();
    s.add_item("iec", "plot_frame", "f", json!({})).unwrap();
    assert!(s.lower().is_empty(), "no list, no mixing");
    s.set_order(&names(&["acme", "nfpa"])).unwrap();
    let lower: Vec<(String, String, String, String)> = s.lower().into_iter().map(|l| (l.kind, l.key, l.standard, l.first)).collect();
    // `a` comes from the first standard, `b` and the frame from the second; iec is not listed.
    assert_eq!(lower, [
        ("plot_frame".to_string(), "f".into(), "nfpa".into(), "acme".into()),
        ("symbol".into(), "b".into(), "nfpa".into(), "acme".into()),
    ]);
    s.set_kind_order("plot_frame", Some(&names(&["iec", "nfpa"]))).unwrap();
    assert_eq!(s.lower().len(), 1, "the frame now comes from the first of its own list, only `b` is lower");
    assert_eq!(s.lower().iter().filter(|l| l.kind == "plot_frame").count(), 0);
}

#[test]
fn the_answer_is_kept_until_the_list_or_an_item_changes() {
    let mut s = Standards::default();
    s.add_item("acme", "title_block", "T", json!({"name": "T"})).unwrap();
    s.set_order(&names(&["acme"])).unwrap();
    let stamp = s.stamp();
    assert!(s.resolve("title_block", "T").is_some() && s.resolve("title_block", "T").is_some());
    assert_eq!(s.stamp(), stamp, "reading changes nothing");
    s.add_item("acme", "title_block", "T", json!({"name": "T2"})).unwrap();
    assert_ne!(s.stamp(), stamp);
    assert_eq!(s.resolve("title_block", "T").unwrap().item["name"], "T2");
    s.remove_item("acme", "title_block", "T");
    assert!(s.resolve("title_block", "T").is_none());
    let copy = s.clone();
    assert!(copy == s);
}

#[test]
fn an_item_is_read_as_the_type_of_its_kind_once() {
    let mut s = Standards::default();
    s.add_item("acme", "title_block", "T", json!({"name": "T"})).unwrap();
    s.set_order(&names(&["acme"])).unwrap();
    let form: &crate::model::forms::Form = s.item("title_block", "T").unwrap();
    assert_eq!(form.name, "T");
    assert!(std::ptr::eq(form, s.item::<crate::model::forms::Form>("title_block", "T").unwrap()));
}

/// A title block named TB with `lines` lines, to tell the standards apart.
fn form(lines: usize) -> crate::model::forms::Form {
    let line = serde_json::from_value(json!({"type": "Line", "a": {"x": 0.0, "y": 0.0}, "b": {"x": 1.0, "y": 1.0}, "width": 0.5})).unwrap();
    crate::model::forms::Form { name: "TB".into(), items: vec![line; lines] }
}

fn lines(prj: &crate::model::Project) -> usize {
    crate::forms::find(prj, "TB").items.len()
}

/// The demo with an ACME and an NFPA standard that have title blocks, plot frames, symbols, macros and arrangements of the same keys.
fn with_standards() -> crate::model::Project {
    use crate::model::{panel::PanelMacro, props::Scheme, symlib::UserSymbol};
    let mut prj = crate::sample::demo_project();
    prj.forms.title_blocks.push(form(0));
    for (standard, text) in [("acme", "acme"), ("nfpa", "nfpa")] {
        let s = &mut prj.standards;
        s.add_item(standard, "title_block", "TB", serde_json::to_value(form(if text == "acme" { 1 } else { 2 })).unwrap()).unwrap();
        s.add_item(standard, "plot_frame", "F", json!({"name": "F", "columns": if text == "acme" { 5 } else { 7 }})).unwrap();
        s.add_item(standard, "symbol", "user:coil", serde_json::to_value(UserSymbol { key: "user:coil".into(), name: text.into(), ..Default::default() }).unwrap()).unwrap();
        s.add_item(standard, "macro", "motors/dol", serde_json::to_value(PanelMacro { name: "motors/dol".into(), description: text.into(), ..Default::default() }).unwrap()).unwrap();
        s.add_item(standard, "property_scheme", "CON", serde_json::to_value(Scheme { name: "CON".into(), ..Default::default() }).unwrap()).unwrap();
    }
    prj
}

#[test]
fn a_project_without_a_list_resolves_as_before() {
    let prj = with_standards();
    assert_eq!(lines(&prj), 0);
    assert!(prj.symbol("user:coil").is_none());
    let plain = crate::sample::demo_project();
    assert!(plain.standards.is_empty());
    assert!(!serde_json::to_string(&plain).unwrap().contains("standards"));
}

#[test]
fn the_lookups_by_name_follow_the_list() {
    let mut prj = with_standards();
    prj.standards.set_order(&names(&["nfpa", "acme"])).unwrap();
    assert_eq!(lines(&prj), 2);
    assert_eq!(crate::frame::find(&prj, "F").columns, 7);
    let name = |prj: &crate::model::Project| match prj.symbol("user:coil") {
        Some(crate::symbols::SymbolRef::User(d)) => d.name.to_string(),
        _ => String::new(),
    };
    assert_eq!(name(&prj), "nfpa");
    assert_eq!(crate::panel::all_macros(&prj).iter().find(|m| m.name == "motors/dol").unwrap().description, "nfpa");
    assert!(crate::props::scheme(&prj, "CON").is_some());
    // Editing the list redraws at once.
    prj.standards.set_order(&names(&["acme"])).unwrap();
    assert_eq!((lines(&prj), crate::frame::find(&prj, "F").columns, name(&prj).as_str()), (1, 5, "acme"));
    assert_eq!(crate::panel::all_macros(&prj).iter().find(|m| m.name == "motors/dol").unwrap().description, "acme");
    // A list of its own for plot frames.
    prj.standards.set_kind_order("plot_frame", Some(&names(&["nfpa"]))).unwrap();
    assert_eq!((lines(&prj), crate::frame::find(&prj, "F").columns), (1, 7));
    prj.standards.set_order(&[]).unwrap();
    prj.standards.set_kind_order("plot_frame", None).unwrap();
    assert_eq!(lines(&prj), 0);
}

#[test]
fn undo_takes_the_list_back() {
    let before = with_standards();
    let mut after = before.clone();
    after.standards.set_order(&names(&["acme"])).unwrap();
    after.standards.pin(3, "nfpa").unwrap();
    let patch = crate::engine::Patch::between(&before, &after).unwrap();
    let mut p = before.clone();
    crate::engine::Op::Rebase(Box::new(patch.clone())).apply(&mut p).unwrap();
    assert!(p == after && lines(&p) == 1);
    crate::engine::Op::Rebase(Box::new(patch.inverse())).apply(&mut p).unwrap();
    assert!(p == before && lines(&p) == 0);
}

#[test]
fn items_of_one_key_in_several_standards_survive_the_split_the_archive_and_the_json() {
    let mut prj = with_standards();
    prj.standards.set_order(&names(&["nfpa", "acme"])).unwrap();
    prj.standards.pin(9, "acme").unwrap();
    // A key a file system refuses.
    prj.standards.add_item("acme", "title_block", "TB: 1/2", json!({"name": "TB: 1/2"})).unwrap();
    assert!(crate::model::Project::from_json(&prj.to_json()).unwrap() == prj);
    let mut files = crate::storage::split(&prj).unwrap();
    let whole = files.clone();
    crate::storage::library::extract(&mut files).unwrap();
    assert!(files.keys().any(|p| p.starts_with("library/acme/title_block/")) && files.keys().any(|p| p.starts_with("library/nfpa/title_block/")));
    assert!(!std::str::from_utf8(&files["project.oecp"]).unwrap().contains("\"items\""), "the items are files of their own");
    let library: crate::storage::Files = files.iter().filter(|(p, _)| crate::storage::library::is_file(p)).map(|(p, c)| (p.clone(), c.clone())).collect();
    let mut back: crate::storage::Files = files.into_iter().filter(|(p, _)| !crate::storage::library::is_file(p)).collect();
    crate::storage::library::restore(&mut back, &library).unwrap();
    let joined = crate::storage::join(&back).unwrap().0;
    assert_eq!(joined.standards, prj.standards);
    assert!(joined == prj);
    assert!(crate::storage::join(&whole).unwrap().0 == prj);
    let bytes = crate::archive::archive_with(&prj, &Default::default(), Vec::new());
    assert!(crate::archive::restore(&bytes).unwrap().0 == prj);
}
