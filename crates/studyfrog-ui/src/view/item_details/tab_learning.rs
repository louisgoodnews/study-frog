//! The Learning tab of the item details notebook: familiarity score, driver factors,
//! historical familiarity curve, and the item's format fit (STORY-0329).

use eframe::egui;

use crate::editor::Editor;
use crate::model::ui_language::label;
use crate::state::State;
use crate::view::kit;

/// Draw the Learning tab.
pub fn draw(state: &State, e: &Editor, ui: &mut egui::Ui) {
    let has_curve = e.curve.as_ref().is_some_and(|c| !c.points.is_empty());
    if has_curve {
        crate::view::item_fam::card(e, ui);
    } else {
        kit::section(ui, &label(&state.lang, "ui-items-learning-familiarity"));
        super::item_card(e, ui, |ui| {
            ui.set_width(ui.available_width());
            ui.weak(label(&state.lang, "ui-items-learning-empty"));
        });
    }
    fit_section(state, e, ui);
}

/// The item's format fit: first tries by format with their sample sizes (STORY-0329).
fn fit_section(state: &State, e: &Editor, ui: &mut egui::Ui) {
    kit::section(ui, &label(&state.lang, "fit-heading"));
    super::item_card(e, ui, |ui| {
        ui.set_width(ui.available_width());
        ui.weak(label(&state.lang, "fit-hint"));
        if e.fit_lines.is_empty() {
            ui.weak(label(&state.lang, "fit-none"));
        }
        for (_, copy) in &e.fit_lines {
            ui.label(copy);
        }
    });
}
