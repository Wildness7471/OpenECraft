use super::*;

#[test]
fn the_configurator_commands_make_typed_steps_that_undo() {
    use crate::builtin::step_testing::{setup, step};
    let (p, prj) = setup();
    for name in ["set_option", "delete_option", "add_rule", "delete_rule"] {
        assert!(crate::builtin::TYPED.contains(&name) && p.command(name).unwrap().ctx.is_some(), "{name}");
    }
    let prj = step(&p, &prj, "set_option", json!({ "name": "Opt", "choices": "a,b", "value": "a" }), true, &[]);
    let with_rule = step(&p, &prj, "add_rule", json!({ "macro": "M", "condition": "Opt=a" }), true, &[]);
    step(&p, &with_rule, "delete_rule", json!({ "number": 1 }), true, &[]);
    step(&p, &prj, "delete_option", json!({ "name": "Opt" }), true, &[]);
}

#[test]
fn made_by_names_the_rule_of_pages_items_and_devices() {
    let (p, mut prj) = crate::builtin::step_testing::setup();
    let lib = openecraft_core::macros::MacroLibrary { macros: vec![openecraft_core::macros::from_page(&prj.pages[1], "Motor")] };
    let by_hand = prj.pages[1].symbols.iter().find(|s| !s.tag.is_empty()).unwrap().clone();
    let run = |prj: &mut Project, name: &str, args: Value| p.run(p.command(name).unwrap(), prj, args.as_object().unwrap());
    let rules = run(&mut prj, "add_rule", json!({ "macro": "Motor", "values": "NAME=Pump" })).unwrap();
    assert_eq!(rules["rules"][0]["key"], "rule1");
    openecraft_core::config::generate(&mut prj, &lib).unwrap();
    let page = prj.pages.last().unwrap().clone();
    let symbol = page.symbols.iter().find(|s| !s.tag.is_empty() && s.tag != by_hand.tag).unwrap();
    let source = json!([{ "rule": "rule1", "number": 1, "page": page.name, "macro": "Motor", "variant": "", "values": {} }]);
    for args in [json!({ "page": page.name }), json!({ "id": page.id }), json!({ "id": symbol.id }), json!({ "device": symbol.tag })] {
        assert_eq!(run(&mut prj, "made_by", args.clone()).unwrap()["made_by"], source, "{args}");
    }
    let all = run(&mut prj, "made_by", json!({ "rule": "rule1" })).unwrap();
    assert_eq!(all["pages"][0]["items"].as_array().unwrap().len(), openecraft_core::ops::all_ids(&page).len());
    assert!(all["devices"].as_array().unwrap().contains(&json!(symbol.tag)));
    for args in [json!({ "page": prj.pages[1].name }), json!({ "id": by_hand.id }), json!({ "device": by_hand.tag })] {
        assert_eq!(run(&mut prj, "made_by", args.clone()).unwrap()["made_by"], json!([]), "{args}");
    }
    for args in [json!({}), json!({ "id": 1, "rule": "rule1" }), json!({ "rule": "rule9" }), json!({ "device": "-Z99" }), json!({ "id": -1 })] {
        assert!(run(&mut prj, "made_by", args.clone()).is_err(), "{args}");
    }
    // The page of a deleted rule still names it.
    run(&mut prj, "delete_rule", json!({ "number": 1 })).unwrap();
    assert_eq!(run(&mut prj, "made_by", json!({ "id": symbol.id })).unwrap()["made_by"][0]["number"], Value::Null);
}
