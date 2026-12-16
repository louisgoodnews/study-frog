//! The Leeches tab of the reports: draws the lists inside a scrolling card.

use super::*;

/// The tab.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(r) = &state.reports else {
        ui.label("Computing the reports…");
        return;
    };
    let leeches: Vec<&LeechRow> = r.analytics.leeches.iter().collect();
    let pair: Vec<&PairRow> = r.analytics.pairs.iter().collect();
    egui::ScrollArea::vertical().show(ui, |ui| {
        kit_card::spanning_frame(ui, egui::Frame::new(), |ui| lists(&leeches, &pair, ui, out));
    });
}
