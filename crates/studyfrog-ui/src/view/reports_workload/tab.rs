//! The Workload tab of the reports: draws the forecast, the exam pacer and the workload against retention.

use super::*;

/// The tab.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(r) = &state.reports else {
        ui.label("Computing the reports…");
        return;
    };
    let plan = &r.analytics.plan;
    egui::ScrollArea::vertical().show(ui, |ui| {
        crate::view::kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {
            forecast(plan, state, ui, out);
            kit::section(ui, "Exam pacer");
            if plan.pacers.is_empty() {
                kit::reading(ui, |ui| ui.label("No stack has an exam or due date ahead. Set one on the stack page or in the calendar."));
            }
            for p in &plan.pacers {
                crate::view::report_pacer::draw(p, ui);
            }
            kit::section(ui, "Workload against desired retention");
            let c = &plan.cmrr;
            crate::view::report_cmrr::draw(&c.vault, c.current, None, "the vault", ui, out);
        });
    });
}
