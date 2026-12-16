//! The Self-assessment and Calibration report: compares subjective diary reflections
//! against objective review accuracy and familiarity over time.

use eframe::egui;

use crate::msg::Msg;
use crate::state::State;

mod overview;
mod timeline;

use overview::overview;
use timeline::over_time;

/// Draw the self-assessment & calibration report tab.
pub fn draw(state: &State, ui: &mut egui::Ui, _out: &mut Vec<Msg>) {
    let Some(reports) = &state.reports else {
        ui.label("Computing the reports…");
        return;
    };
    let cal = &reports.calibration;

    egui::ScrollArea::vertical().show(ui, |ui| {
        crate::view::kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {
            overview(cal, ui);
            ui.add_space(16.0);
            over_time(cal, ui);
        });
    });
}
