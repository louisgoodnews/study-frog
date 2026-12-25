use super::*;
use crate::view::games::{ui_text, ui_text_args};

/// Draws the debrief of an encode gate session: the items and how each was answered.
pub(in crate::view::games::encode_gate) fn draw_debrief(
    s: &EncodeGateSession,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let recalled = s.recalled_count.to_string();
    let total = s.items.len().to_string();
    let missed = s.missed_uids.len().to_string();
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(text(ui, ui_text("games-encode-complete"), Tier::Heading).strong());
        ui.add_space(4.0);
        ui.label(ui_text_args(
            "games-encode-debrief",
            &[
                ("recalled", &recalled),
                ("total", &total),
                ("missed", &missed),
            ],
        ));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if !s.missed_uids.is_empty()
                && kit::primary_button(
                    ui,
                    &ui_text_args("games-drill-missed", &[("count", &missed)]),
                )
                .on_hover_text(ui_text("games-encode-drill-hint"))
                .clicked()
            {
                send(out, Phase2Msg::DrillMissed(s.missed_uids.clone()));
            }
            if kit::quiet_button(ui, &ui_text("games-back-to-setup"))
                .on_hover_text(ui_text("games-back-to-setup-hint"))
                .clicked()
            {
                send(out, Phase2Msg::Close);
            }
        });
    });
}
