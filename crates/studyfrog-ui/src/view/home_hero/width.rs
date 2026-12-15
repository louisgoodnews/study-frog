//! The width of a panel's content: a panel spans the row, and the prose in it keeps the reading measure (TASK-0331).

use eframe::egui::{self, RichText};

use crate::typo;

/// Lays out `add` with the reading measure as its widest line, left-aligned, so prose in a wide panel stays at the
/// width a line is read at (TASK-0331).
pub fn measured<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.scope(|ui| {
        ui.set_max_width(typo::measure(ui));
        add(ui)
    })
    .inner
}

/// A paragraph of weak text at the reading measure (TASK-0331).
pub fn prose(ui: &mut egui::Ui, text: impl Into<RichText>) {
    measured(ui, |ui| {
        ui.weak(text);
    });
}
