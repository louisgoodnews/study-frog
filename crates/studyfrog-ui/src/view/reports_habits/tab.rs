//! The Habits tab of the reports: draws the clock and the within-run sections.

use super::*;

/// The tab.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(r) = &state.reports else {
        ui.label("Computing the reports…");
        return;
    };
    let a = &r.analytics;
    let min = match state.explorer.min_bucket {
        0 => MIN_BUCKET_REVIEWS,
        n => n,
    };
    let chrono = with_windows(a.chronotype.clone(), min);
    egui::ScrollArea::vertical().show(ui, |ui| {
        crate::view::kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {
            clock(&chrono, min, ui, out);
            ui.add_space(16.0);
            fatigue(&a.fatigue, ui);
        });
    });
}
