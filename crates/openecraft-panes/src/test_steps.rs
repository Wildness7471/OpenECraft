//! What the tests of the panes that write through operations check of a step, in one place.

use crate::session::Session;
use openecraft_core::model::Project;

/// The project of `session` as it is now.
pub fn project(session: &Session) -> Project {
    Project::clone(&session.prj)
}

/// The name of the last undo step of the history log.
pub fn last_step(session: &Session) -> String {
    session.history.log().entries().last().expect("a step").txn.command.clone()
}

/// Runs `f`, checks that it wrote one undo step named `name` that takes the project back exactly, and redoes it.
pub fn one_step<R>(session: &mut Session, name: &str, f: impl FnOnce(&mut Session) -> R) -> R {
    one_step_of_any_name(session, |session| {
        let r = f(session);
        assert_eq!(last_step(session), name);
        r
    })
}

/// [`one_step`] without a look at the name of the step.
pub fn one_step_of_any_name<R>(session: &mut Session, f: impl FnOnce(&mut Session) -> R) -> R {
    let before = project(session);
    let rev = session.history.rev;
    let r = f(session);
    let after = project(session);
    assert_ne!(after, before, "the step changed the project");
    assert_eq!(session.history.rev, rev + 1, "one undo step");
    session.undo();
    assert_eq!(project(session), before, "undo");
    session.redo();
    assert_eq!(project(session), after, "redo");
    r
}

/// Runs `f`, checks that nothing changed and no step was recorded.
pub fn no_step<R>(session: &mut Session, f: impl FnOnce(&mut Session) -> R) -> R {
    let (before, rev) = (project(session), session.history.rev);
    let r = f(session);
    assert_eq!(project(session), before);
    assert_eq!(session.history.rev, rev);
    r
}

/// Runs `f`, which is refused: nothing changes, no step is recorded and no edit stays open. Gives the error.
pub fn refused<R: std::fmt::Debug>(session: &mut Session, f: impl FnOnce(&mut Session) -> Result<R, String>) -> String {
    let (before, rev, writes) = (project(session), session.history.rev, session.prj.writes());
    let error = f(session).expect_err("refused");
    assert_eq!(project(session), before);
    assert_eq!((session.history.rev, session.prj.writes(), session.has_open_ops()), (rev, writes, false));
    error
}

/// The middles of the texts `text` drawn in `shape`.
fn find(shape: &egui::Shape, text: &str, at: &mut Vec<egui::Pos2>) {
    match shape {
        egui::Shape::Text(t) if t.galley.text() == text => at.push(t.pos + t.galley.rect.center().to_vec2()),
        egui::Shape::Vec(v) => v.iter().for_each(|s| find(s, text, at)),
        _ => {}
    }
}

/// Clicks the first text `text` of a pane drawn without a window; gives what the pane answered to the click.
pub fn click<T>(ctx: &egui::Context, text: &str, mut pane: impl FnMut(&mut egui::Ui) -> T) -> T {
    let mut frame = |events: Vec<egui::Event>| {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600., 3000.))), events, ..Default::default() };
        let mut out = None;
        let egui::FullOutput { shapes, mut textures_delta, .. } = ctx.run_ui(input, |ui| out = Some(pane(ui)));
        textures_delta.clear();
        let mut at = Vec::new();
        shapes.iter().for_each(|c| find(&c.shape, text, &mut at));
        (out.unwrap(), at)
    };
    // The first frames give the grids and the scroll areas their size.
    for _ in 0..2 {
        frame(Vec::new());
    }
    let pos = *frame(Vec::new()).1.first().unwrap_or_else(|| panic!("{text} is in the pane"));
    let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    frame(vec![egui::Event::PointerMoved(pos), button(true)]);
    frame(vec![button(false)]).0
}

/// The sizes of the texts a frame of `f` draws, and the size of the heading of the theme.
pub fn text_sizes(f: impl FnMut(&mut egui::Ui)) -> (Vec<f32>, f32) {
    fn walk(shape: &egui::Shape, sizes: &mut Vec<f32>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, sizes)),
            egui::Shape::Text(t) => sizes.extend(t.galley.job.sections.iter().map(|s| s.format.font_id.size)),
            _ => {}
        }
    }
    let ctx = egui::Context::default();
    let heading = ctx.global_style().text_styles[&egui::TextStyle::Heading].size;
    let egui::FullOutput { shapes, mut textures_delta, .. } = ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000., 900.))), ..Default::default() }, f);
    let mut sizes = Vec::new();
    shapes.iter().for_each(|s| walk(&s.shape, &mut sizes));
    textures_delta.clear();
    (sizes, heading)
}

/// Draws frames of `f` in a short window until its scrolling has ended; the texts seen whole in the last one.
pub fn texts_seen(ctx: &egui::Context, mut f: impl FnMut(&mut egui::Ui)) -> Vec<String> {
    fn walk(shape: &egui::Shape, clip: egui::Rect, seen: &mut Vec<String>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, clip, seen)),
            egui::Shape::Text(t) if clip.contains_rect(t.visual_bounding_rect()) => seen.push(t.galley.text().to_string()),
            _ => {}
        }
    }
    let mut seen = Vec::new();
    for _ in 0..20 {
        let time = ctx.input(|i| i.time) + 0.1;
        let egui::FullOutput { shapes, mut textures_delta, .. } = ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400., 600.))), time: Some(time), ..Default::default() }, &mut f);
        seen.clear();
        shapes.iter().for_each(|s| walk(&s.shape, s.clip_rect, &mut seen));
        textures_delta.clear();
    }
    seen
}
