//! The Leeches tab of the reports: draws the lists inside a scrolling card.

use super::*;
use crate::view::reports::i18n::{set_lang, text};

/// The tab.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    set_lang(&state.lang);
    let Some(r) = &state.reports else {
        ui.label(text(&state.lang, "reports-computing"));
        return;
    };
    let leeches: Vec<&LeechRow> = r.analytics.leeches.iter().collect();
    let pair: Vec<&PairRow> = r.analytics.pairs.iter().collect();
    egui::ScrollArea::vertical().show(ui, |ui| {
        kit_card::spanning_frame(ui, egui::Frame::new(), |ui| lists(&leeches, &pair, ui, out));
    });
}
