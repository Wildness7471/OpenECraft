use super::*;

#[test]
fn the_pane_lists_blocks_without_writing() {
    let mut session = Session::new(openecraft_core::sample::demo_project(), None);
    session.edit(Origin::Editor, "edit_report_blocks", |prj| prj.report_blocks.push(ReportBlock { name: "Strips".into(), ..Default::default() }));
    let rev = session.history.rev;
    let mut st = ReportBlocksUi { selected: Some(0), ..Default::default() };
    let mut out = ReportBlocksOut::default();
    let ctx = egui::Context::default();
    ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900., 700.))), ..Default::default() }, |ui| {
        out = report_blocks_pane(&mut session, &mut st, &[], ui);
    })
    .drop_without_applying_deltas();
    assert!(out.notice.is_none() && !out.generate_all && !out.output_target);
    assert_eq!(session.history.rev, rev);
    assert_eq!(st.name, "Strips");
}
