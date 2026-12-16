//! The search hits of the help screen: one button per page that mentions the query.

use eframe::egui;
use studyfrog_service::help::Hit;

use super::send;
use crate::help_types::HelpMsg;
use crate::msg::Msg;

/// The hits of a search, or a note that no page mentions the query; a click opens the page.
pub(super) fn hits(hits: &[Hit], query: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if hits.is_empty() {
        ui.weak(format!("No page mentions \"{}\".", query.trim()));
    }
    for h in hits {
        let text = format!("{}\n{}", h.title, h.snippet);
        let width = ui.available_width();
        let button = egui::Button::new(text)
            .min_size(egui::vec2(width, 0.0))
            .wrap();
        if ui
            .add(button)
            .on_hover_text("Opens this help page.")
            .clicked()
        {
            send(out, HelpMsg::Open(h.page.clone()));
        }
    }
}
