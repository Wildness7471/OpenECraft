use openecraft_core::sizing::*;

use openecraft_core::model::*;
use openecraft_core::netlist::Netlist;
use openecraft_core::parts::FnKind;
use openecraft_core::issue::Severity;
use crate::design_crate::sizing::{assign, circuit, sym, wire};

#[test]
fn voltage_drop_of_a_motor_cable() {
    let mut prj = Project::new_default();
    for (i, x) in [100.0, 108.0, 116.0].into_iter().enumerate() {
        sym(&mut prj, "term", x, 100.0, "-X1", &(i + 1).to_string());
        wire(&mut prj, x, 104.0, x, 196.0, "");
        prj.pages[0].wires.last_mut().unwrap().cable = "-W1".into();
        prj.pages[0].wires.last_mut().unwrap().core = ["BN", "BK", "GY"][i].into();
    }
    sym(&mut prj, "motor3", 100.0, 200.0, "-M1", "");
    assign(&mut prj, "-M1", "ACME.MOT", FnKind::Motor3, "U1 V1 W1 PE", "1.9 A", "400 V");
    prj.cables.push(Cable { id: 900, tag: "-W1".into(), cores: "BN BK GY GNYE".into(), cross_section: "1.5 mm²".into(), length: 50.0, ..Default::default() });
    let an = openecraft_analysis::checked_analysis(&prj);
    let d = cable_drops(&prj, &an.connections);
    assert_eq!(d.len(), 1);
    let d = &d[0];
    assert_eq!((d.load.as_str(), d.current, d.voltage, d.three_phase), ("-M1", Some(1.9), Some(400.0), true));
    let du = 3f32.sqrt() * 1.9 * 50.0 * 0.0225 / 1.5;
    let (v, pct) = d.drop.unwrap();
    assert!((v - du).abs() < 1e-3 && (pct - du / 4.0).abs() < 1e-3);
    assert_eq!(d.ampacity, Some(13.5));
    assert!(!an.issues.iter().any(|i| i.message().contains("voltage drop")));
    assert_eq!(an.report(&prj, ReportKind::CableSizing).unwrap().rows.len(), 1);

    // 500 m of 1.5 mm² is too much.
    prj.cables[0].length = 500.0;
    let an = openecraft_analysis::checked_analysis(&prj);
    assert!(an.issues.iter().any(|i| i.severity == Severity::Warning && i.message().starts_with("-W1: voltage drop")));
}

#[test]
fn wires_behind_a_breaker_and_its_contacts_must_carry_its_current() {
    let (prj, _, load) = circuit("2.5 mm²", "1.5 mm²", "16 A");
    let nl = Netlist::build(&prj, true);
    let open = Netlist::build(&prj, false);
    let o = overloads(&prj, &nl, &open);
    assert_eq!(o.len(), 1, "{o:?}");
    assert_eq!((o[0].device.as_str(), o[0].rated, o[0].ampacity, o[0].target.1), ("-F1", 16.0, 13.5, load));
    let an = openecraft_analysis::checked_analysis(&prj);
    assert!(an.issues.iter().any(|i| i.severity == Severity::Error && i.message() == "Cross-section 1.5 mm² carries 13.5 A, less than the 16 A of -F1"));
    // A smaller breaker protects them.
    let (prj, _, _) = circuit("2.5 mm²", "1.5 mm²", "10 A");
    assert!(overloads(&prj, &Netlist::build(&prj, true), &Netlist::build(&prj, false)).is_empty());
}
