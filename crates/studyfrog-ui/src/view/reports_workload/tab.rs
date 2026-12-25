//! The Workload tab of the reports: draws the forecast, the exam pacer and the workload against retention.

use super::*;
use crate::view::reports::i18n::{set_lang, text};

/// The tab.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    set_lang(lang);
    let Some(r) = &state.reports else {
        ui.label(text(lang, "reports-computing"));
        return;
    };
    let plan = &r.analytics.plan;
    egui::ScrollArea::vertical().show(ui, |ui| {
        crate::view::kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {
            forecast(plan, state, ui, out);
            kit::section(ui, &text(lang, "reports-workload-pacer-heading"));
            if plan.pacers.is_empty() {
                kit::reading(ui, |ui| {
                    ui.label(text(lang, "reports-workload-pacer-empty"))
                });
            }
            for p in &plan.pacers {
                crate::view::report_pacer::draw(p, ui);
            }
            kit::section(ui, &text(lang, "reports-workload-cmrr-heading"));
            let c = &plan.cmrr;
            let vault_name = text(lang, "reports-cmrr-the-vault");
            crate::view::report_cmrr::draw(&c.vault, c.current, None, &vault_name, ui, out);
        });
    });
}
