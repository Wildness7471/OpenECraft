//! The standards of the project: its ordered list, edited as a line of names.

use super::App;
use egui::RichText;
use openecraft_core::engine::Origin;
use openecraft_i18n::tr;

impl App {
    pub(super) fn standards_body(&mut self, ui: &mut egui::Ui) {
        let current = self.session.prj.standards.order().join(", ");
        ui.label(RichText::new(tr("Standards in order")).strong());
        ui.weak(tr("The first standard that has an item wins; General is always last. Separate the names with commas, for example: acme, nfpa. Without a list the project uses General only."));
        let text = self.settings.standards.get_or_insert_with(|| current.clone());
        let done = ui.add(egui::TextEdit::singleline(text).desired_width(360.0)).lost_focus();
        if !self.settings.standards_error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.settings.standards_error);
        }
        if !done {
            return;
        }
        let names: Vec<String> = self.settings.standards.take().unwrap_or_default().split(',').map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect();
        // A name that is no standard name is refused with the reason, the list stays.
        match self.session.prj.standards.clone().set_order(&names) {
            Err(why) => self.settings.standards_error = why,
            Ok(()) => {
                self.settings.standards_error.clear();
                if names.join(", ") != current {
                    self.session.edit(Origin::Editor, "set_standards", |prj| prj.standards.set_order(&names).is_ok());
                }
            }
        }
    }
}
