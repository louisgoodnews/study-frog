//! The reports: retention by time since the last review, how long answers take, and the review
//! load ahead. Every bar carries its numbers as text, so nothing depends on seeing the bar.

use eframe::egui;

use crate::explorer_ui::ReportTab;
use crate::msg::Msg;
use crate::state::State;
use crate::view::kit;
use crate::view::reports_header;

mod forecast;
mod hints;
mod labels;
mod latency;
mod retention;

use forecast::forecast;
pub(super) use hints::most as hint_items;
use hints::hints;
use latency::latency;
use retention::retention;

/// The headline, the tabs, then either the performance explorer or the three memory reports.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    reports_header::headline(state, ui, out);
    ui.add_space(4.0);
    reports_header::tabs(state, ui, out);
    let name = reports_header::tab_name(state.explorer.tab);
    studyfrog_logging::debug!("drawing the {} report", name);
    let _timer = studyfrog_debugging::timed("reports", name);
    match state.explorer.tab {
        ReportTab::Performance => crate::view::explorer::draw(state, ui, out),
        ReportTab::Memory => memory(state, ui),
        ReportTab::Familiarity => crate::view::reports_fam::draw(state, ui, out),
        ReportTab::Calibration => crate::view::reports_calibration::draw(state, ui, out),
        ReportTab::Cognitive => crate::view::reports_cognitive::draw(state, ui, out),
        ReportTab::Runs => crate::view::reports_runs::draw(state, ui, out),
        ReportTab::Habits => crate::view::reports_habits::draw(state, ui, out),
        ReportTab::Leeches => crate::view::reports_leeches::draw(state, ui, out),
        ReportTab::Workload => crate::view::reports_workload::draw(state, ui, out),
        ReportTab::Bio => crate::view::games::draw_bio_report(state, ui, out),
    }
}

/// All three memory reports.
fn memory(state: &State, ui: &mut egui::Ui) {
    let Some(r) = &state.reports else {
        ui.label("Computing the reports…");
        return;
    };
    if r.reviews == 0 {
        kit::reading(ui, |ui| {
            ui.label("There are no reviews yet. Rehearse a few items and come back.")
        });
    }
    egui::ScrollArea::vertical().show(ui, |ui| {
        crate::view::kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {
            retention(r, ui);
            crate::view::reports_survival::draw(&r.analytics.survival, ui);
            ui.add_space(16.0);
            latency(r, ui);
            ui.add_space(16.0);
            hints(r, &state.lang, ui);
            ui.add_space(16.0);
            forecast(r, ui);
        });
    });
}
