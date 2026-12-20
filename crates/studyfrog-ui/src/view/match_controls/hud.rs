//! The top row of Match mode: the matched count, the timer, the streak, and the Exit, New round and Restart buttons.

use eframe::egui::{self, RichText};
use studyfrog_rehearsal::match_mode::format_match_time;

use crate::match_ui::{MatchMsg, MatchUiState};
use crate::msg::Msg;
use crate::theme::Palette;

/// Top HUD row: matched count, monotonic timer, streak, Restart, New round, and Exit.
pub(in crate::view) fn draw_hud(
    ms: &MatchUiState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    p: &Palette,
) {
    let session = &ms.session;
    ui.horizontal(|ui| {
        let total = session.tiles.len() / 2;
        let matched = total.saturating_sub(session.pairs_remaining);
        ui.label(
            RichText::new(format!("Pairs: {matched}/{total}"))
                .size(crate::typo::size(ui, crate::typo::Tier::Label))
                .strong(),
        );

        ui.with_layout(
            egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
            |ui| {
                ui.label(
                    RichText::new(format_match_time(session.elapsed_ms))
                        .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                        .strong(),
                );
            },
        );

        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if ui
                .button("Exit")
                .on_hover_text("Leaves Match mode.")
                .clicked()
            {
                out.push(Msg::Match(MatchMsg::Leave));
            }
            if ui
                .button("New round")
                .on_hover_text("Deals a fresh set of pairs from the selected scope.")
                .clicked()
            {
                out.push(Msg::Match(MatchMsg::NewRound));
            }
            if ui
                .button("Restart")
                .on_hover_text("Reshuffles the current round.")
                .clicked()
            {
                out.push(Msg::Match(MatchMsg::Restart));
            }
            let streak_color = if session.streak > 1 {
                p.accent
            } else {
                p.text_weak
            };
            ui.label(
                RichText::new(format!("Streak: {}x", session.streak))
                    .size(crate::typo::size(ui, crate::typo::Tier::Label))
                    .color(streak_color)
                    .strong(),
            );
        });
    });
}
