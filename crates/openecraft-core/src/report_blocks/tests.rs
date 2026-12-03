use super::*;
use crate::forms::{FilterOp, ReportScheme, RowFilter, SortKey};
use crate::sample::demo_project;

fn block(name: &str, kind: ReportKind) -> ReportBlock {
    ReportBlock { name: name.into(), kind: kind.into(), ..Default::default() }
}

fn block_pages_of(prj: &Project, name: &str) -> Vec<usize> {
    report_pages(prj, Some(name))
}

#[test]
fn wildcards() {
    assert!(matches("", "-X1"));
    assert!(matches("-X*", "-X12"));
    assert!(matches("-x?", "-X1"));
    assert!(!matches("-X?", "-X12"));
    assert!(matches("-A1, -X*", "-X3"));
    assert!(!matches("-A1; -B*", "-X3"));
}

#[test]
fn schemes_filter_and_sort_the_rows() {
    let prj = demo_project();
    let an = Analysis::checked(&prj);
    let table = &an.report(&prj, ReportKind::ConnectionList).unwrap();
    let form = ReportForm {
        filters: vec![RowFilter { column: "Cable".into(), op: FilterOp::Equals, value: "-w1".into() }],
        sort: vec![SortKey { column: "Core".into(), descending: true }],
        ..Default::default()
    };
    let t = scheme_table(table, Some(&form));
    let cores: Vec<&str> = t.rows.iter().map(|r| r[8].as_str()).collect();
    assert_eq!(cores, vec!["GY", "GNYE", "BN", "BK"]);
    assert_eq!(t.rows.len(), t.targets.len());
    // Unknown columns are ignored.
    let form = ReportForm { filters: vec![RowFilter { column: "Nope".into(), op: FilterOp::Empty, value: String::new() }], ..Default::default() };
    assert_eq!(scheme_table(table, Some(&form)).rows.len(), table.rows.len());
    assert!(RowFilter { op: FilterOp::NotEmpty, ..Default::default() }.passes("x"));
    assert!(RowFilter { op: FilterOp::StartsWith, value: "-K".into(), ..Default::default() }.passes("-k1:A1"));
}

#[test]
fn named_schemes_are_found_by_report_and_name() {
    let mut prj = Project::default();
    prj.forms.reports.insert(ReportKind::DeviceList.into(), ReportForm { title: "Default".into(), ..Default::default() });
    let form = ReportForm { title: "Workshop".into(), ..Default::default() };
    prj.forms.schemes.push(ReportScheme { name: "Workshop".into(), kind: ReportKind::DeviceList.into(), form });
    assert_eq!(forms::report_form(&prj, ReportKind::DeviceList, "Workshop").unwrap().title, "Workshop");
    assert_eq!(forms::report_form(&prj, ReportKind::DeviceList, "").unwrap().title, "Default");
    assert_eq!(forms::report_form(&prj, ReportKind::DeviceList, "Other").unwrap().title, "Default");
    assert!(forms::report_form(&prj, ReportKind::BillOfMaterials, "Workshop").is_none());
    assert_eq!(forms::scheme_names(&prj, ReportKind::DeviceList), vec!["Workshop".to_string()]);
}

#[test]
fn blocks_generate_one_page_set_per_group_and_replace_them() {
    let mut prj = demo_project();
    prj.forms.schemes.push(ReportScheme { name: "Short".into(), kind: ReportKind::CableConnections.into(), form: ReportForm { rows: 3, ..Default::default() } });
    prj.report_blocks.push(ReportBlock { scheme: "Short".into(), function: "A1".into(), ..block("Cables", ReportKind::CableConnections) });
    let an = Analysis::checked(&prj);
    let before = prj.pages.len();
    // -W1 has four cores: two pages with three rows each.
    assert_eq!(generate(&mut prj, &an, 0), Ok(2));
    let pages = block_pages_of(&prj, "Cables");
    assert_eq!(pages.len(), 2);
    assert_eq!(prj.pages.len(), before + 2);
    let names: Vec<String> = pages.iter().map(|&i| prj.pages[i].name.clone()).collect();
    assert_eq!(prj.pages[pages[0]].function, "A1");
    let an = Analysis::checked(&prj);
    let first = page_table(&prj, &an, pages[0]).unwrap();
    let second = page_table(&prj, &an, pages[1]).unwrap();
    assert_eq!((first.rows.len(), second.rows.len()), (3, 1));
    assert!(first.continued && !second.continued);
    assert_eq!(first.title, "Cable connection diagram -W1");
    assert_eq!(second.rows[0][4], "GNYE");
    // Generating again keeps place and page names.
    assert_eq!(generate(&mut prj, &an, 0), Ok(2));
    let again = block_pages_of(&prj, "Cables");
    assert_eq!(again, pages);
    assert_eq!(again.iter().map(|&i| prj.pages[i].name.clone()).collect::<Vec<_>>(), names);
    // Released pages stop the block.
    prj.pages[pages[0]].locked = true;
    assert!(generate(&mut prj, &an, 0).is_err());
    assert_eq!(prj.pages.len(), before + 2);
}

#[test]
fn report_tables_get_totals_shading_and_alignment() {
    let mut prj = demo_project();
    let page = prj.pages.iter().position(|p| p.kind == PageKind::Report(ReportKind::BillOfMaterials.into())).unwrap();
    let an = Analysis::checked(&prj);
    let table = an.report(&prj, ReportKind::BillOfMaterials).unwrap();
    let qty = column(&table, "Qty").unwrap();
    let sum: f64 = table.rows.iter().filter_map(|r| cell_number(&r[qty]).map(|n| n.0)).sum();
    let form = ReportForm {
        totals: vec!["Qty".into()],
        // All rows on the page: the total row follows the last one.
        rows: 80,
        shade_rows: true,
        align: [("Qty".to_string(), crate::symbols::Anchor::Right)].into(),
        ..Default::default()
    };
    prj.forms.reports.insert(ReportKind::BillOfMaterials.into(), form);
    let t = page_table(&prj, &an, page).unwrap();
    assert_eq!(t.more, 0);
    assert!(t.shade_rows);
    assert_eq!(t.align[qty], crate::symbols::Anchor::Right);
    assert_eq!(t.align[0], crate::symbols::Anchor::Left);
    assert_eq!(t.totals[0], "Total");
    assert_eq!(t.totals[qty], format!("{sum}"));
    assert!(crate::svg::page_svg_with(&prj, &crate::reports::Analysis::with_builtin(&prj), page).contains(">Total<"));
}

#[test]
fn totals_sum_numbers_with_their_unit() {
    assert_eq!(cell_number(" 2,5 m"), Some((2.5, "m")));
    assert_eq!(cell_number("-3"), Some((-3.0, "")));
    assert_eq!(cell_number("m 2"), None);
    let table = Table {
        headers: ["Tag", "Length", "Note"].map(crate::params::Text::Borrowed).to_vec(),
        widths: vec![1.0; 3],
        rows: vec![vec!["-W1".into(), "1.5 m".into(), "x".into()], vec!["-W2".into(), "2,25 m".into(), "".into()], vec!["-W3".into(), "".into(), "".into()]],
        targets: vec![None; 3],
    };
    let totals = total_row(&table, &[0, 1, 2], &[0, 1, 2], &["Length".into()]);
    assert_eq!(totals, vec!["Total", "3.75 m", ""]);
    // Only the rows given (e.g. those of one group).
    assert_eq!(total_row(&table, &[1], &[1], &["Length".into()]), vec!["2.25 m"]);
    assert_eq!(total_row(&table, &[0], &[0], &["Nothing".into()]), vec![""]);
}

#[test]
fn frozen_tables_keep_where_their_rows_lead() {
    let mut prj = demo_project();
    let (cover, last) = (prj.pages[0].id, prj.pages.last().unwrap().id);
    let id = prj.new_id();
    let mut page = Page::new(id, "99", "Contents", PageKind::Report(ReportId::new("plugin_contents")));
    let table = PageTable { title: "Contents".into(), headers: vec!["Page".into()], rows: vec![vec!["1".into()], vec!["2".into()], vec!["3".into()]], links: vec![Some([cover, 0]), None, Some([last, 5])], ..Default::default() };
    page.report = Some(ReportPart { frozen: Some(table), ..Default::default() });
    prj.pages.push(page);
    // Saved with the project and led to by page id: moving the pages keeps the links.
    let mut back = Project::from_json(&prj.to_json()).unwrap();
    back.pages.rotate_right(1);
    let at = back.pages.iter().position(|p| p.id == id).unwrap();
    let t = page_table(&back, &Analysis::default(), at).unwrap();
    let pos = |id: u64| back.pages.iter().position(|p| p.id == id).unwrap();
    assert_eq!(t.targets, [Some((pos(cover), 0)), None, Some((pos(last), 5))]);
    // A page that was deleted leads nowhere.
    back.pages.retain(|p| p.id != cover);
    let at = back.pages.iter().position(|p| p.id == id).unwrap();
    assert_eq!(page_table(&back, &Analysis::default(), at).unwrap().targets[0], None);
    // Output into another project, the rows lead nowhere.
    let mut target = Project::default();
    output_to_project(&prj, &Analysis::default(), &[prj.pages.len() - 1], &mut target).unwrap();
    assert!(target.pages[1].report.as_ref().and_then(|r| r.frozen.as_ref()).is_some_and(|f| f.links.is_empty()));
}
