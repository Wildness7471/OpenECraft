use super::*;
use crate::properties::{self, DataType, Object, PropDef};
use crate::units::UnitGroup;
use crate::model::Project;

fn power() -> PropDef {
    PropDef { key: "user.power".into(), name: "Power".into(), ty: DataType::Quantity, unit_group: "power".into(), unit: "kW".into(), ..Default::default() }
}

#[test]
fn quantity_is_read_in_si_and_shown_in_the_display_unit() {
    let d = power();
    assert_eq!(d.parse("5,5 kW").unwrap(), PropValue::Quantity(5500.0));
    assert_eq!(d.check("5.5 kW").unwrap(), "5500");
    assert_eq!(d.format("5500"), "5.5 kW");
    assert_eq!(d.parse("7").unwrap(), PropValue::Quantity(7.0), "no unit: the SI unit");
    assert_eq!(PropValue::Quantity(5500.0).display_in(UnitGroup::Power.unit("W").unwrap()).unwrap(), "5500 W");
    assert_eq!(d.parse("").unwrap(), PropValue::None);
}

#[test]
fn quantity_text_has_no_floating_point_noise() {
    let d = power();
    assert_eq!(d.check("2,01 kW").unwrap(), "2010");
    for kw in ["2.01", "4.02", "4.06", "8.03"] {
        let text = d.check(&format!("{kw} kW")).unwrap();
        assert_eq!(d.format(&text), format!("{kw} kW"));
        assert_eq!(d.check(&format!("{kw} kW")).unwrap(), d.check(&format!("{} W", kw.parse::<f64>().unwrap() * 1000.0)).unwrap());
    }
}

#[test]
fn a_unit_of_another_group_is_refused() {
    let err = power().parse("5 m").unwrap_err();
    assert!(err.contains("5 m"), "{err}");
    assert!(power().check("abc").is_err());
}

#[test]
fn built_in_numbers_keep_their_text() {
    let prj = Project::default();
    let d = properties::def(&prj, "device.rated_voltage").unwrap();
    assert!(d.quantity_group().is_none());
    assert_eq!(d.check("24.0").unwrap(), "24.0");
    assert_eq!(d.check("2,5").unwrap(), "2.5");
    assert_eq!(d.parse("2,5").unwrap(), PropValue::Decimal(2.5));
    assert_eq!(d.format("24"), "24 V");
}

#[test]
fn simple_types_parse_to_their_variant() {
    let prj = Project::default();
    let d = |k: &str| properties::def(&prj, k).unwrap().clone();
    assert_eq!(d("device.poles").parse(" 3 ").unwrap(), PropValue::Int(3));
    assert_eq!(d("device.safety_relevant").parse("yes").unwrap(), PropValue::Bool(true));
    assert_eq!(d("device.safety_relevant").parse("0").unwrap().to_text(), "false");
    assert_eq!(d("device.installed").parse("2026-10-24").unwrap(), PropValue::Date("2026-10-24".into()));
    assert!(d("device.installed").parse("24.10.2026").is_err());
    assert_eq!(d("device.ip").parse("ip54").unwrap().to_text(), "IP54");
}

#[test]
fn typed_values_are_read_and_written_through_the_text_api() {
    let mut prj = Project::default();
    properties::define(&mut prj, PropDef { class: properties::ObjectClass::Project, ..power() }).unwrap();
    let obj = Object::Project;
    properties::set(&mut prj, &obj, "user.power", "5,5 kW").unwrap();
    assert_eq!(properties::get(&prj, &obj, "user.power"), "5500");
    assert_eq!(properties::get_value(&prj, &obj, "user.power"), PropValue::Quantity(5500.0));
    assert_eq!(properties::display(&prj, &obj, "user.power"), "5.5 kW");
    assert!(properties::set(&mut prj, &obj, "user.power", "5 m").is_err());
    assert_eq!(properties::get(&prj, &obj, "user.power"), "5500", "a refused value changes nothing");
    properties::set_value(&mut prj, &obj, "user.power", &PropValue::Quantity(1500.0)).unwrap();
    assert_eq!(properties::display(&prj, &obj, "user.power"), "1.5 kW");
    properties::set_value(&mut prj, &obj, "user.power", &PropValue::None).unwrap();
    assert_eq!(properties::get_value(&prj, &obj, "user.power"), PropValue::None);
    properties::set_value(&mut prj, &obj, "project.customer", &PropValue::Text("ACME".into())).unwrap();
    assert_eq!(properties::get_value(&prj, &obj, "project.customer"), PropValue::Text("ACME".into()));
}
