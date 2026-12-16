//! The empty state of Match mode: a spinner while the pairs load, the error, or the note that there are too few pairs.

use eframe::egui::{self, RichText};

use crate::match_ui::{MatchMsg, MatchUiState};
use crate::modal::ModalMsg;
use crate::msg::Msg;
use crate::theme::Palette;
use crate::view::{home_hero, kit};

/// Honest loading, error, or empty state when fewer than 2 valid vault pairs exist.
pub(in crate::view) fn draw_empty_state(
    ms: &MatchUiState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    p: &Palette,
) {
    ui.add_space(16.0);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if ms.loading {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Loading flashcards and questions from your vault...");
            });
            return;
        }
        if let Some(err) = &ms.error {
            ui.label(
                RichText::new("Could not load Match pairs")
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .color(p.danger)
                    .strong(),
            );
            ui.add_space(4.0);
            ui.label(err);
            return;
        }
        ui.label(
            RichText::new("Not enough cards or questions to match")
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Match mode needs at least 2 flashcards or questions with both a prompt and an answer in the selected scope.",
            )
            .color(p.text_weak),
        );
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            if ms.stack_path.is_some()
                && ui
                    .button("Use entire vault")
                    .on_hover_text("Switches Match scope to include every stack in this vault.")
                    .clicked()
            {
                out.push(Msg::Match(MatchMsg::SetScope(None)));
            }
            if kit::primary_button(ui, "Create an item")
                .on_hover_text("Opens the dialog to add a new flashcard or question.")
                .clicked()
            {
                out.push(Msg::Modal(ModalMsg::OpenCreate));
            }
        });
    });
}
