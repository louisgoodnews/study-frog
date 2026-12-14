//! The first-run tour offer on Home: a card that spans the row (TASK-0333, DEC-0063).
use eframe::egui::{self, RichText};

use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::{kit, kit_card};

/// The first-run tour offer: it stays until the user starts it or says not now. The card spans the row; its
/// sentence stays at the reading measure.
pub(super) fn tour_card(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let frame = egui::Frame::new()
        .fill(palette_of(ui).surface)
        .stroke(egui::Stroke::new(1.0, palette_of(ui).border))
        .corner_radius(10)
        .inner_margin(14);
    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
        let card = kit_card::spanning_frame(ui, frame, |ui| {
            let title = label(&state.lang, "home-tour-title").into_owned();
            ui.label(RichText::new(title).strong());
            let intro = label(&state.lang, "home-tour-intro").into_owned();
            kit::reading(ui, |ui| {
                ui.label(intro);
            });
            ui.horizontal(|ui| {
                let start = label(&state.lang, "home-tour-start-button").into_owned();
                let start_hint = label(&state.lang, "home-tour-start-hint").into_owned();
                if kit::primary_button(ui, &start)
                    .on_hover_text(start_hint)
                    .clicked()
                {
                    out.push(Msg::Modal(crate::modal_types::ModalMsg::TourStart));
                }
                let decline = label(&state.lang, "home-tour-decline-button").into_owned();
                let decline_hint = label(&state.lang, "home-tour-decline-hint").into_owned();
                if kit::quiet_button(ui, &decline)
                    .on_hover_text(decline_hint)
                    .clicked()
                {
                    out.push(Msg::Modal(crate::modal_types::ModalMsg::TourDecline));
                }
            });
        });
        let name = label(&state.lang, "home-tour-group").into_owned();
        card.response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, &name));
    });
    ui.add_space(12.0);
}
