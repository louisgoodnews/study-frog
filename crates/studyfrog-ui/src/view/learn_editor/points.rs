//! The points that stop the learn mode being saved, or the line that says it is ready.

use eframe::egui::{self, RichText};

use crate::learn_editor::LearnEditor;
use crate::theme::palette_of;

/// The reasons the mode cannot be saved yet, or a line saying it is ready.
pub(super) fn points(e: &LearnEditor, ui: &mut egui::Ui) {
    let p = palette_of(ui);
    if e.reasons.is_empty() {
        ui.label(RichText::new("Ready to save: the mode can run.").color(p.success));
        return;
    }
    ui.label(
        RichText::new("Before it can be saved:")
            .color(p.warning)
            .strong(),
    );
    for r in &e.reasons {
        ui.label(format!("• {r}"));
    }
}
