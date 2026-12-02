use super::*;
use crate::model::properties::{DataType, Group, Library};
use crate::model::DeviceData;
use crate::properties::{define, get, origin, set, Origin};

fn project() -> Project {
    let mut prj = Project::default();
    prj.devices.insert("-M1".into(), DeviceData::default());
    prj
}

fn dev() -> Object {
    Object::Device("-M1".into())
}

fn user(key: &str) -> PropDef {
    PropDef { key: key.into(), name: key.into(), class: ObjectClass::Device, group: Group::User, ..Default::default() }
}

/// A block property: its value is its format's unless an override level allows one.
fn block(key: &str, text: &str, overrides: &[&str]) -> PropDef {
    PropDef { override_levels: overrides.iter().map(|s| s.to_string()).collect(), format: FormatDef { text: text.into(), ..Default::default() }, ..user(key) }
}

fn id_of(prj: &Project, key: &str) -> PropId {
    properties::def(prj, key).unwrap().id
}

fn text_of(prj: &Project, key: &str) -> String {
    properties::def(prj, key).unwrap().format.text.clone()
}

#[test]
fn a_definition_without_a_format_stays_as_it_was_and_old_files_load() {
    let old = r#"{"properties":[{"id":65536,"key":"user.note","name":"Note","class":"Device","group":"User","type":"Text"}]}"#;
    let lib = Library::from_json(old).unwrap();
    assert!(lib.properties[0].format.is_empty());
    let saved = lib.to_json();
    assert!(!saved.contains("format"), "{saved}");
    assert_eq!(Library::from_json(&saved).unwrap(), lib);
    // The format is saved with its bindings and read back the same.
    let mut prj = project();
    define(&mut prj, user("user.code")).unwrap();
    define(&mut prj, block("user.label", "\"X\" & user.code", &["library"])).unwrap();
    let json = prj.property_db.to_json();
    assert!(json.contains("\"format\"") && json.contains("\"bindings\""), "{json}");
    assert_eq!(Library::from_json(&json).unwrap(), prj.property_db);
}

#[test]
fn the_format_gives_the_value_and_a_rename_keeps_value_text_and_comments_after_save_and_reload() {
    let mut prj = project();
    define(&mut prj, user("user.code")).unwrap();
    let text = "-- the label of a device\n\"X\" & user.code & \"/\" & code -- both forms\n";
    define(&mut prj, block("user.label", text, &["library"])).unwrap();
    set(&mut prj, &dev(), "user.code", "A7").unwrap();
    assert_eq!(get(&prj, &dev(), "user.label"), "XA7/A7");
    assert_eq!(origin(&prj, &dev(), "user.label"), Origin::Model);
    let code = id_of(&prj, "user.code");
    assert_eq!(properties::def(&prj, "user.label").unwrap().format.bindings.iter().filter(|b| b.id == code).count(), 2);

    schema::rename(&mut prj, code, "user.ident").unwrap();
    let renamed = "-- the label of a device\n\"X\" & user.ident & \"/\" & ident -- both forms\n";
    assert_eq!(text_of(&prj, "user.label"), renamed);
    assert_eq!(get(&prj, &dev(), "user.label"), "XA7/A7");

    let reloaded = Project::from_json(&prj.to_json()).unwrap();
    assert_eq!(text_of(&reloaded, "user.label"), renamed);
    assert_eq!(get(&reloaded, &dev(), "user.label"), "XA7/A7");
    assert_eq!(id_of(&reloaded, "user.ident"), code);
}

#[test]
fn a_rename_that_makes_the_short_name_ambiguous_writes_the_full_key() {
    let mut prj = project();
    define(&mut prj, user("user.code")).unwrap();
    define(&mut prj, user("other.ident")).unwrap();
    define(&mut prj, block("user.label", "code", &["library"])).unwrap();
    set(&mut prj, &dev(), "user.code", "A7").unwrap();
    let code = id_of(&prj, "user.code");
    schema::rename(&mut prj, code, "user.ident").unwrap();
    assert_eq!(text_of(&prj, "user.label"), "user.ident");
    assert_eq!(get(&prj, &dev(), "user.label"), "A7");
}

#[test]
fn a_stale_text_still_reads_the_bound_property() {
    let mut prj = project();
    define(&mut prj, user("user.code")).unwrap();
    define(&mut prj, block("user.label", "user.code", &["library"])).unwrap();
    set(&mut prj, &dev(), "user.code", "A7").unwrap();
    // The key changed without the text (another tool, a merge): the binding still finds it.
    prj.property_db.properties.iter_mut().find(|d| d.key == "user.code").unwrap().key = "user.ident".into();
    assert_eq!(get(&prj, &dev(), "user.label"), "A7");
}

#[test]
fn a_cycle_gives_every_property_in_it_an_error_not_a_hang() {
    let mut prj = project();
    define(&mut prj, block("user.a", "\"a\" & user.b", &["library"])).unwrap();
    define(&mut prj, block("user.b", "\"b\" & user.a", &["library"])).unwrap();
    for key in ["user.a", "user.b"] {
        assert_eq!(get(&prj, &dev(), key), ERROR_TEXT, "{key}");
        let message = error(&prj, &dev(), key).unwrap();
        assert!(message.contains("cycle") && message.contains("user.a") && message.contains("user.b"), "{message}");
    }
    // Bound to each other after both exist, and a property that reads itself.
    define(&mut prj, block("user.a", "\"a\" & user.b", &["library"])).unwrap();
    define(&mut prj, block("user.c", "user.c", &["library"])).unwrap();
    assert_eq!(get(&prj, &dev(), "user.a"), ERROR_TEXT);
    assert_eq!(get(&prj, &dev(), "user.c"), ERROR_TEXT);
    // Another property that reads one of them fails too; the others are still computed.
    define(&mut prj, block("user.d", "user.a", &["library"])).unwrap();
    define(&mut prj, block("user.ok", "\"fine\"", &["library"])).unwrap();
    assert_eq!(get(&prj, &dev(), "user.d"), ERROR_TEXT);
    assert_eq!(get(&prj, &dev(), "user.ok"), "fine");
    // The same property on two objects is no cycle.
    prj.devices.insert("-M2".into(), DeviceData::default());
    define(&mut prj, block("user.x", "\"x\"", &["library"])).unwrap();
    assert_eq!(get(&prj, &Object::Device("-M2".into()), "user.x"), "x");
}

#[test]
fn chains_share_one_budget_and_nest_only_so_deep() {
    let mut prj = project();
    define(&mut prj, block("user.p0", "\"x\"", &["library"])).unwrap();
    let depth = MAX_NESTING + 24;
    for i in 1..depth {
        define(&mut prj, block(&format!("user.p{i}"), &format!("user.p{}", i - 1), &["library"])).unwrap();
    }
    assert_eq!(get(&prj, &dev(), &format!("user.p{}", MAX_NESTING - 1)), "x");
    let last = format!("user.p{}", depth - 1);
    assert_eq!(get(&prj, &dev(), &last), ERROR_TEXT);
    assert!(error(&prj, &dev(), &last).unwrap().contains("nested"), "{:?}", error(&prj, &dev(), &last));
    // A property that reads the one below twice doubles the work at every level: the total
    // stays within one budget instead of multiplying.
    define(&mut prj, block("user.w0", "\"x\"", &["library"])).unwrap();
    for i in 1..14 {
        define(&mut prj, block(&format!("user.w{i}"), &format!("user.w{} & user.w{}", i - 1, i - 1), &["library"])).unwrap();
    }
    assert_eq!(get(&prj, &dev(), "user.w3").len(), 8);
    assert_eq!(get(&prj, &dev(), "user.w13"), ERROR_TEXT);
    let m = error(&prj, &dev(), "user.w13").unwrap();
    assert!(m.contains(&format_lang::DEFAULT_BUDGET.to_string()), "{m}");
    // The pool is the evaluation's, not the thread's: the next read starts again.
    assert_eq!(get(&prj, &dev(), "user.w3").len(), 8);
}

fn long_format() -> String {
    format!("join(\",\", {})", vec!["1"; 6000].join(", "))
}

#[test]
fn a_format_over_budget_gives_an_error_and_the_others_are_computed() {
    let mut prj = project();
    define(&mut prj, block("user.big", &long_format(), &["library"])).unwrap();
    define(&mut prj, block("user.small", "\"ok\"", &["library"])).unwrap();
    assert_eq!(get(&prj, &dev(), "user.big"), ERROR_TEXT);
    let m = error(&prj, &dev(), "user.big").unwrap();
    assert!(m.contains("10000"), "{m}");
    assert_eq!(get(&prj, &dev(), "user.small"), "ok");
    assert_eq!(error(&prj, &dev(), "user.small"), None);
}

#[test]
fn a_removed_property_gives_a_clear_error() {
    let mut prj = project();
    define(&mut prj, user("user.code")).unwrap();
    define(&mut prj, block("user.label", "if(false, user.code, \"x\")", &["library"])).unwrap();
    define(&mut prj, block("user.reads", "\"a\" & user.code", &["library"])).unwrap();
    set(&mut prj, &dev(), "user.code", "A7").unwrap();
    assert_eq!(get(&prj, &dev(), "user.reads"), "aA7");
    let code = id_of(&prj, "user.code");
    schema::remove(&mut prj, code).unwrap();
    // The branch that is not taken reads nothing.
    assert_eq!(get(&prj, &dev(), "user.label"), "x");
    assert_eq!(get(&prj, &dev(), "user.reads"), ERROR_TEXT);
    let m = error(&prj, &dev(), "user.reads").unwrap();
    assert!(m.contains("user.code") && m.contains("removed"), "{m}");
}

#[test]
fn an_own_value_wins_only_where_an_override_level_allows_it() {
    let mut prj = project();
    define(&mut prj, user("user.code")).unwrap();
    set(&mut prj, &dev(), "user.code", "A7").unwrap();
    define(&mut prj, block("user.fixed", "\"f\" & user.code", &["library"])).unwrap();
    assert!(set(&mut prj, &dev(), "user.fixed", "mine").unwrap_err().contains("format"));
    assert_eq!(get(&prj, &dev(), "user.fixed"), "fA7");

    define(&mut prj, block("user.open", "\"f\" & user.code", &["object"])).unwrap();
    assert_eq!(get(&prj, &dev(), "user.open"), "fA7");
    set(&mut prj, &dev(), "user.open", "mine").unwrap();
    assert_eq!(get(&prj, &dev(), "user.open"), "mine");
    assert_eq!(origin(&prj, &dev(), "user.open"), Origin::Stored);
    assert!(properties::overridden(&prj, &dev(), "user.open"));
    assert_eq!(properties::inherited(&prj, &dev(), "user.open").unwrap(), "fA7");
    // An override level taken away: the stale value is not shown and cannot be set again.
    define(&mut prj, block("user.open", "\"f\" & user.code", &["library"])).unwrap();
    assert_eq!(get(&prj, &dev(), "user.open"), "fA7");
    assert!(set(&mut prj, &dev(), "user.open", "again").is_err());
    set(&mut prj, &dev(), "user.open", "").unwrap();
    // The project level, where it is allowed.
    define(&mut prj, block("user.open", "\"f\" & user.code", &["project"])).unwrap();
    properties::set_project_default(&mut prj, "user.open", "everywhere").unwrap();
    assert_eq!(get(&prj, &dev(), "user.open"), "everywhere");
}

#[test]
fn quantities_are_read_with_their_units_and_stored_in_si() {
    let mut prj = project();
    let current = PropDef { ty: DataType::Quantity, unit_group: "current".into(), unit: "A".into(), ..user("user.i") };
    define(&mut prj, current).unwrap();
    set(&mut prj, &dev(), "user.i", "12 A").unwrap();
    define(&mut prj, block("user.level", "if(user.i > 10 A, \"high\", \"low\")", &["library"])).unwrap();
    assert_eq!(get(&prj, &dev(), "user.level"), "high");
    let double = PropDef { ty: DataType::Quantity, unit_group: "current".into(), unit: "A".into(), ..block("user.twice", "user.i * 2", &["library"]) };
    define(&mut prj, double).unwrap();
    assert_eq!(get(&prj, &dev(), "user.twice"), "24");
    assert_eq!(properties::display(&prj, &dev(), "user.twice"), "24 A");
}

#[test]
fn what_a_format_reads_is_recorded() {
    let mut prj = project();
    define(&mut prj, user("user.code")).unwrap();
    define(&mut prj, block("user.inner", "user.code", &["library"])).unwrap();
    set(&mut prj, &dev(), "user.code", "A7").unwrap();
    let c = evaluate_text(&prj, &dev(), "\"X\" & user.inner").unwrap();
    assert_eq!(c.value, Value::Text("XA7".into()));
    assert!(c.steps > 0);
    let keys: Vec<&str> = c.reads.iter().map(|r| r.key.as_str()).collect();
    assert_eq!(keys, ["user.inner", "user.code"]);
    assert_eq!(c.reads[0].object, "device:-M1");
    let bad = evaluate_text(&prj, &dev(), "\"X\" &").unwrap_err();
    assert!(describe("\"X\" &", &bad).contains("at character"));
    let unknown = evaluate_text(&prj, &dev(), "nothing_like_it").unwrap();
    assert!(matches!(unknown.value, Value::Error(_)));
}

#[test]
fn a_format_with_a_syntax_error_or_several_values_is_refused() {
    let mut prj = project();
    assert!(define(&mut prj, block("user.bad", "\"open", &["library"])).is_err());
    assert!(prj.property_db.properties.is_empty());
    let indexed = PropDef { indices: 3, ..block("user.tap", "\"x\"", &["library"]) };
    assert!(define(&mut prj, indexed).is_err());
    // A name no property has is left unbound and reported where the format is read.
    define(&mut prj, block("user.later", "nothing_yet", &["library"])).unwrap();
    assert!(properties::def(&prj, "user.later").unwrap().format.bindings.is_empty());
    assert_eq!(get(&prj, &dev(), "user.later"), ERROR_TEXT);
    define(&mut prj, user("nothing_yet")).unwrap();
    set(&mut prj, &dev(), "nothing_yet", "now").unwrap();
    assert_eq!(get(&prj, &dev(), "user.later"), "now");
}

#[test]
fn a_merge_that_gives_a_property_a_new_id_keeps_the_formats_bound() {
    // Their `user.base` has an id that a property of mine has: mine keeps its own id.
    let mut theirs = project();
    theirs.client = 1;
    define(&mut theirs, user("user.base")).unwrap();
    define(&mut theirs, block("user.shown", "\"<\" & user.base & \">\"", &["library"])).unwrap();
    let their_base = id_of(&theirs, "user.base");
    let make = || {
        let mut mine = project();
        define(&mut mine, user("user.base")).unwrap();
        mine.property_db.properties.push(PropDef { id: their_base, ..user("user.blocker") });
        mine
    };

    let mut mine = make();
    assert!(properties::merge_library(&mut mine, theirs.property_db.clone()) >= 2);
    let base = id_of(&mine, "user.base");
    assert_ne!(base, their_base);
    let shown = properties::def(&mine, "user.shown").unwrap();
    assert_eq!(shown.format.bindings.len(), 1);
    assert!(shown.format.bindings.iter().all(|b| b.id == base), "{:?}", shown.format.bindings);
    set(&mut mine, &dev(), "user.base", "v").unwrap();
    assert_eq!(get(&mine, &dev(), "user.shown"), "<v>");
    schema::rename(&mut mine, base, "user.root").unwrap();
    assert_eq!(text_of(&mine, "user.shown"), "\"<\" & user.root & \">\"");
    assert_eq!(get(&mine, &dev(), "user.shown"), "<v>");

    // The merge of the libraries alone does the same.
    let mut lib = mine_library(&make());
    assert_eq!(lib.merge(theirs.property_db.clone(), 0), 2);
    let base = lib.properties.iter().find(|d| d.key == "user.base").unwrap().id;
    assert_ne!(base, their_base);
    let shown = lib.properties.iter().find(|d| d.key == "user.shown").unwrap();
    assert!(shown.format.bindings.iter().all(|b| b.id == base), "{:?}", shown.format.bindings);
}

fn mine_library(prj: &Project) -> Library {
    prj.property_db.clone()
}

#[test]
fn block_properties_read_through_a_hop() {
    let mut prj = project();
    define(&mut prj, user("user.code")).unwrap();
    let function = PropDef { class: ObjectClass::Function, ..block("user.f_label", "\"F:\" & device.user.code", &["library"]) };
    define(&mut prj, function).unwrap();
    let spans = &properties::def(&prj, "user.f_label").unwrap().format.bindings;
    assert_eq!(spans.len(), 1);
    assert_eq!(&text_of(&prj, "user.f_label")[spans[0].start..spans[0].end], "user.code");
    set(&mut prj, &dev(), "user.code", "A7").unwrap();
    prj.pages[0].symbols.push(crate::model::SymbolInst { id: 10, sym: "motor3".into(), tag: "-M1".into(), ..Default::default() });
    assert_eq!(get(&prj, &Object::Function(10), "user.f_label"), "F:A7");
    let id = id_of(&prj, "user.code");
    schema::rename(&mut prj, id, "user.ident").unwrap();
    assert_eq!(text_of(&prj, "user.f_label"), "\"F:\" & device.user.ident");
    assert_eq!(get(&prj, &Object::Function(10), "user.f_label"), "F:A7");
}
