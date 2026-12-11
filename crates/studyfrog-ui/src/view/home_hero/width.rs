//! The width of a panel's content: a panel spans the row, and the prose in it keeps the reading measure (TASK-0331).

use eframe::egui::{self, RichText};

use crate::typo;
use crate::view::kit_card::spanning_frame;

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

/// The content of a screen as wide as the row it is drawn in, with its content at the left edge (TASK-0331). The
/// parent layout centres its children, so the layout is top-down and left-aligned first.
pub fn full_row<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
        spanning_frame(ui, egui::Frame::new(), add).inner
    })
    .inner
}
