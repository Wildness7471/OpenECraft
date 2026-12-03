use openecraft_analysis::{builtin_reports, page_svg};
use openecraft_core::forms::{self, ReportForm, ReportScheme};
use openecraft_core::model::*;
use openecraft_core::report_blocks::*;
use openecraft_core::reports::Analysis;
use openecraft_core::sample::demo_project;

/// Generates all report blocks with the built-in reports.
fn generate_all(prj: &mut Project) -> Result<usize, String> {
    generate_all_with(prj, builtin_reports())
}

fn block(name: &str, kind: ReportKind) -> ReportBlock {
    ReportBlock { name: name.into(), kind: kind.into(), ..Default::default() }
}

fn block_pages_of(prj: &Project, name: &str) -> Vec<usize> {
    report_pages(prj, Some(name))
}

#[test]
fn group_filter_and_whole_report_blocks() {
    let mut prj = demo_project();
    prj.report_blocks.push(ReportBlock { groups: "-Y*".into(), ..block("None", ReportKind::TerminalDiagram) });
    prj.report_blocks.push(ReportBlock { per_group: false, ..block("All", ReportKind::DeviceList) });
    let pages = generate_all(&mut prj).unwrap();
    assert_eq!(pages, 1, "no strip matches -Y*, the device list fits one page");
    let all = block_pages_of(&prj, "All");
    let an = Analysis::checked(&prj);
    let t = page_table(&prj, &an, all[0]).unwrap();
    assert_eq!(t.rows.len(), an.report(&prj, ReportKind::DeviceList).unwrap().rows.len());
    // The block is saved with the project.
    let back = Project::from_json(&prj.to_json()).unwrap();
    assert_eq!(back.report_blocks, prj.report_blocks);
    assert_eq!(back.pages[all[0]].report, prj.pages[all[0]].report);
}

#[test]
fn line_up_pages_draw_the_strip() {
    let mut prj = demo_project();
    prj.report_blocks.push(block("Line-up", ReportKind::TerminalLineup));
    generate_all(&mut prj).unwrap();
    let page = block_pages_of(&prj, "Line-up")[0];
    let an = Analysis::checked(&prj);
    let t = page_table(&prj, &an, page).unwrap();
    let labels: Vec<&str> = t.lineup.iter().filter(|b| !b.accessory).map(|b| b.label.as_str()).collect();
    assert_eq!(labels, vec!["1", "2", "3", "PE"]);
    assert_eq!(t.lineup.len(), t.rows.len());
    let svg = page_svg(&prj, page);
    assert!(svg.contains(">PE<"));
}

#[test]
fn report_pages_are_output_into_other_projects() {
    let mut src = demo_project();
    src.info.name = "Conveyor".into();
    src.report_blocks.push(block("Terminals", ReportKind::TerminalDiagram));
    generate_all(&mut src).unwrap();
    let an = Analysis::checked(&src);
    let pages = report_pages(&src, Some("Terminals"));
    let mut target = Project::default();
    target.info.name = "Plant".into();
    assert_eq!(output_to_project(&src, &an, &pages, &mut target), Ok(1));
    assert_eq!(target.pages.len(), 2);
    let out = target.pages.len() - 1;
    let frozen = target.pages[out].report.as_ref().and_then(|r| r.frozen.clone()).unwrap();
    assert_eq!(frozen.source, "Conveyor");
    assert!(frozen.rows.iter().any(|r| r[1] == "PE"));
    // The fixed page does not depend on the target's schematic.
    let an_target = Analysis::checked(&target);
    assert_eq!(page_table(&target, &an_target, out).unwrap().rows, frozen.rows);
    let svg = page_svg(&target, out);
    assert!(svg.contains("Output from project Conveyor"));
    // Output again: replaced, not added; through the file as well.
    let all = report_pages(&src, None);
    let (json, n) = output_to_file(&src, &an, &all, &target.to_json()).unwrap();
    assert_eq!(n, all.len());
    let back = Project::from_json(&json).unwrap();
    assert_eq!(back.pages.len(), 1 + all.len());
    assert!(back.pages[1..].iter().all(|p| p.report.as_ref().is_some_and(|r| r.frozen.is_some())));
    let mut ids: Vec<u64> = back.pages.iter().map(|p| p.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), back.pages.len());
}

#[test]
fn renaming_keeps_blocks_schemes_and_pages_together() {
    let mut prj = demo_project();
    prj.forms.schemes.push(ReportScheme { name: "A".into(), kind: ReportKind::TerminalDiagram.into(), form: ReportForm::default() });
    prj.report_blocks.push(ReportBlock { scheme: "A".into(), ..block("Strips", ReportKind::TerminalDiagram) });
    prj.report_blocks.push(block("Other", ReportKind::DeviceList));
    generate_all(&mut prj).unwrap();
    assert!(!rename_block(&mut prj, "Strips", "Other"), "name in use");
    assert!(!rename_block(&mut prj, "Strips", " "));
    assert!(rename_block(&mut prj, "Strips", "Terminals"));
    assert_eq!(report_pages(&prj, Some("Terminals")).len(), 1);
    assert!(report_pages(&prj, Some("Strips")).is_empty());
    assert!(forms::rename_scheme(&mut prj, ReportKind::TerminalDiagram, "A", "Workshop"));
    assert!(!forms::rename_scheme(&mut prj, ReportKind::DeviceList, "Workshop", "B"), "scheme of another report");
    assert_eq!(prj.report_blocks[0].scheme, "Workshop");
    let page = report_pages(&prj, Some("Terminals"))[0];
    assert_eq!(prj.pages[page].report.as_ref().unwrap().scheme, "Workshop");
    // Generating again finds the renamed pages instead of adding new ones.
    let n = prj.pages.len();
    generate_all(&mut prj).unwrap();
    assert_eq!(prj.pages.len(), n);
}
