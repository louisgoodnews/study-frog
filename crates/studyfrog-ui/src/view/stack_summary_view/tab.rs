//! The Summary tab of a stack: draws the cards, the exam pacer and the columns of lists.

use super::*;
use crate::model::ui_language::label;

/// The tab.
pub fn draw(state: &State, folder: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let held = state
        .library
        .stack_view
        .summary
        .as_ref()
        .filter(|(f, _, _)| f == folder);
    let Some((_, _, s)) = held else {
        ui.label(label(lang, "ui-items-summary-loading"));
        return;
    };
    let now_ms = state.wall_ms;
    cards(s, ui);
    if let Some(p) = crate::view::report_pacer::of_stack(state, folder) {
        kit::section(ui, &label(lang, "ui-items-exam-pacer"));
        crate::view::report_pacer::draw(p, ui);
    }
    ui.columns(2, |cols| {
        let (left, right) = cols.split_at_mut(1);
        let (left, right) = (&mut left[0], &mut right[0]);
        kit::group(
            left,
            &label(lang, "ui-items-summary-status-overview"),
            |ui| ring(s, ui),
        );
        kit::group(left, &label(lang, "ui-items-summary-activity"), |ui| {
            feed(lang, s, now_ms, ui, out)
        });
        kit::group(right, &label(lang, "ui-items-summary-priorities"), |ui| {
            priorities(s, ui)
        });
        kit::group(right, &label(lang, "ui-items-summary-types"), |ui| {
            types(s, ui)
        });
        kit::group(right, &label(lang, "ui-items-summary-substacks"), |ui| {
            if s.substacks.is_empty() {
                ui.weak(label(lang, "ui-items-summary-no-substacks"));
            }
            for sub in &s.substacks {
                substack(lang, sub, ui, out);
            }
        });
    });
}
