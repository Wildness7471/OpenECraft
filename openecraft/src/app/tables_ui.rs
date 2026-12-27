use openecraft_i18n::tr_fmt;
use super::App;
use openecraft_core::tables::TableKind;
pub(crate) use openecraft_panes::app::tables_ui::*;

impl App {
    /// Applies a CSV or Excel file to the table it was exported from; asks first when working sections keep some of its
    /// cells as they are.
    pub(super) fn import_table(&mut self, ctx: &egui::Context, kind: TableKind, bytes: &[u8]) {
        let sections = self.sections();
        match import_kept(&mut self.session, &self.plugins, kind, bytes, &sections) {
            Some(kept) => self.import_kept = Some((kind, bytes.to_vec(), kept)),
            None => self.import_open_cells(ctx, kind, bytes),
        }
    }

    fn import_open_cells(&mut self, ctx: &egui::Context, kind: TableKind, bytes: &[u8]) {
        let sections = self.sections();
        match import_csv(&mut self.session, &self.plugins, kind, bytes, &sections) {
            Ok(done) if done.problems.is_empty() => self.notify(ctx, tr_fmt!("{} cells changed", done.changed)),
            Ok(done) => self.notify(ctx, tr_fmt!("{} cells changed, {} problems: {}", done.changed, done.problems.len(), done.problems.join("; "))),
            Err(e) => self.notify_error(ctx, tr_fmt!("Table import failed: {}", e)),
        }
    }

    /// The question of [`App::import_table`].
    pub(super) fn import_kept_window(&mut self, ctx: &egui::Context) {
        let Some((_, _, kept)) = &self.import_kept else { return };
        let Some(import) = import_question(ctx, kept) else { return };
        if let Some((kind, bytes, _)) = self.import_kept.take().filter(|_| import) {
            self.import_open_cells(ctx, kind, &bytes);
        }
    }
}

#[cfg(test)]
mod tests;
