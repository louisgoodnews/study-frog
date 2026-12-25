//! The points that stop the learn mode being saved, or the line that says it is ready.

use eframe::egui::{self, RichText};

use crate::learn_editor::LearnEditor;
use crate::theme::palette_of;
use crate::view::games::ui_text;

/// The reasons the mode cannot be saved yet, or a line saying it is ready.
pub(super) fn points(e: &LearnEditor, ui: &mut egui::Ui) {
    let p = palette_of(ui);
    if e.reasons.is_empty() {
        ui.label(RichText::new(ui_text("ui-editor-learn-ready")).color(p.success));
        return;
    }
    ui.label(
        RichText::new(ui_text("ui-editor-learn-before-save"))
            .color(p.warning)
            .strong(),
    );
    for r in &e.reasons {
        ui.label(format!("• {r}"));
    }
}
