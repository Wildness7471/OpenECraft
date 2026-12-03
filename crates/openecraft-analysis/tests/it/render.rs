use openecraft_core::render::*;

use openecraft_core::geom::P;
use openecraft_core::model::*;
use openecraft_core::symbols::Anchor;

#[derive(Default)]
struct Rec {
    rects: Vec<(P, P)>,
    texts: Vec<(P, String, f32, Anchor)>,
    styled: Vec<(P, String, TextStyle)>,
    polys: Vec<(Vec<P>, Ink, bool)>,
    urls: Vec<(P, P, String)>,
    lines: Vec<Ink>,
    line_positions: Vec<(P,P)>,
    page_links: Vec<(P,P,usize)>,
    images: Vec<(String, [P; 4])>,
    now: Option<String>,
    line_layers: Vec<Option<String>>,
    text_inks: Vec<(String, Ink)>,
}

#[test]
fn graphical_plug_diagram_and_plc_assignment() {
    use openecraft_core::forms::ReportForm;
    use openecraft_core::model::ReportKind;
    let mut prj = openecraft_core::sample::demo_project();
    for kind in [ReportKind::PlugDiagram, ReportKind::PlcAssignment] {
        prj.forms.reports.insert(kind.into(), ReportForm { graphic: true, ..Default::default() });
    }
    let at = prj.pages.len();
    openecraft_core::ops::add_page(&mut prj, PageKind::Report(ReportKind::PlugDiagram.into()), at);
    openecraft_core::ops::add_page(&mut prj, PageKind::Report(ReportKind::PlcAssignment.into()), at + 1);
    let an = openecraft_analysis::builtin_analysis(&prj);
    for (page, heading) in [(at, "Socket side"), (at + 1, "Inputs from")] {
        let table = openecraft_core::report_blocks::page_table(&prj, &an, page).unwrap();
        assert!(table.graphic);
        let mut d = Rec::default();
        draw_page(&mut d, &prj, &an.index, &an, page, &Opts::default());
        let texts: Vec<&str> = d.texts.iter().map(|t| t.1.as_str()).collect();
        assert!(texts.contains(&heading), "{texts:?}");
        if let Some(first) = table.rows.first() {
            assert!(texts.contains(&first[0].as_str()), "group heading {}", first[0]);
        }
    }
    let plc = openecraft_core::report_blocks::page_table(&prj, &an, at + 1).unwrap();
    assert!(!plc.rows.is_empty(), "the demo has PLC points");
    assert!(openecraft_core::report_blocks::has_graphic(ReportKind::PlugDiagram) && openecraft_core::report_blocks::has_graphic(ReportKind::PlcAssignment));
}

#[test]
fn graphical_terminal_and_cable_diagrams() {
    use openecraft_core::forms::ReportForm;
    use openecraft_core::model::ReportKind;
    let mut prj = openecraft_core::sample::demo_project();
    let data = prj.strips.entry("-X1".into()).or_default();
    data.jumpers.insert("1".into(), 1);
    data.jumpers.insert("2".into(), 1);
    for kind in [ReportKind::TerminalDiagram, ReportKind::CableDiagram] {
        prj.forms.reports.insert(kind.into(), ReportForm { graphic: true, ..Default::default() });
    }
    let at = prj.pages.len();
    openecraft_core::ops::add_page(&mut prj, PageKind::Report(ReportKind::TerminalDiagram.into()), at);
    openecraft_core::ops::add_page(&mut prj, PageKind::Report(ReportKind::CableDiagram.into()), at + 1);
    let an = openecraft_analysis::builtin_analysis(&prj);
    let table = openecraft_core::report_blocks::page_table(&prj, &an, at).unwrap();
    assert!(table.graphic);
    assert_eq!(table.per_page, openecraft_core::report_blocks::GRAPHIC_ROWS_PER_PAGE);

    let mut d = Rec::default();
    draw_page(&mut d, &prj, &an.index, &an, at, &Opts::default());
    let texts: Vec<&str> = d.texts.iter().map(|t| t.1.as_str()).collect();
    assert!(texts.contains(&"-X1"), "strip heading");
    for label in ["1", "2", "3", "PE"] {
        assert!(texts.contains(&label), "terminal {label}");
    }
    assert!(texts.iter().any(|t| t.starts_with("Plug-in jumper")), "jumper listed below: {texts:?}");
    // A box per terminal (4) and a bar per end bracket / end plate (4), and the frame.
    assert!(d.rects.len() >= 8, "{} boxes", d.rects.len());
    assert!(!texts.contains(&"External (top)"), "no table header");

    let mut d = Rec::default();
    draw_page(&mut d, &prj, &an.index, &an, at + 1, &Opts::default());
    let texts: Vec<&str> = d.texts.iter().map(|t| t.1.as_str()).collect();
    assert!(texts.iter().any(|t| t.starts_with("-W1")), "cable band heading: {texts:?}");

    // Without the switch the table is drawn.
    prj.forms.reports.clear();
    let an = openecraft_analysis::builtin_analysis(&prj);
    assert!(!openecraft_core::report_blocks::page_table(&prj, &an, at).unwrap().graphic);
    assert!(openecraft_core::report_blocks::has_graphic(ReportKind::CableDiagram) && !openecraft_core::report_blocks::has_graphic(ReportKind::DeviceList));
}

impl Draw for Rec {
    fn line(&mut self, a: P, b: P, _: f32, ink: Ink, _: bool) {
        self.lines.push(ink);
        self.line_positions.push((a,b));
        self.line_layers.push(self.now.clone());
    }
    fn poly(&mut self, pts: &[P], _: bool, _: f32, ink: Ink, fill: bool) {
        self.polys.push((pts.to_vec(), ink, fill));
    }
    fn circle(&mut self, _: P, _: f32, _: f32, _: Ink, _: bool) {}
    fn text(&mut self, pos: P, text: &str, size: f32, h: Anchor, _: VAnchor, _: Ink) {
        self.texts.push((pos, text.into(), size, h));
    }
    fn styled_text(&mut self, pos: P, text: &str, style: &TextStyle, ink: Ink) {
        self.styled.push((pos, text.into(), *style));
        self.text_inks.push((text.into(), ink));
        self.text(pos, text, style.size, style.h, style.v, ink);
    }
    fn rect(&mut self, a: P, b: P, _: f32, _: Ink, _: bool) {
        self.rects.push((a, b));
    }
    fn link_url(&mut self, min: P, max: P, url: &str) {
        self.urls.push((min, max, url.into()));
    }
    fn link(&mut self, min:P, max:P, page:usize) { self.page_links.push((min,max,page)); }
    fn layer(&mut self, name: Option<&str>) { self.now = name.map(String::from); }
    fn image_quad(&mut self, img: &ImageItem, corners: &[P; 4]) {
        self.images.push((img.file.name.clone(), *corners));
    }
}
