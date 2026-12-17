//! Survival, Sequence, and Quiz Grid game views (`EPIC-079`).
mod rest;
pub(crate) use rest::*;

use eframe::egui::{self, RichText};
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::sequence::{SequenceSession, sequence_debrief};
use studyfrog_rehearsal::survival::{
    SurvivalOutcome, SurvivalSession, current_survival_item, survival_debrief,
};

use crate::msg::Msg;
use crate::setup::games::Phase2Msg;
use crate::theme::palette_of;
use crate::typo::{Tier, text};
use crate::view::kit;

/// Pushes a phase two message onto the output.
fn send(out: &mut Vec<Msg>, m: Phase2Msg) {
    out.push(Msg::Phase2(m));
}

/// Draws a game header with its title and a close button on the right.
pub(super) fn header_with_close(title: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        ui.label(text(ui, title, Tier::Heading).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if kit::quiet_button(ui, "Close")
                .on_hover_text("Returns to rehearsal setup.")
                .clicked()
            {
                send(out, Phase2Msg::Close);
            }
        });
    });
    ui.add_space(6.0);
}

/// Draws the actions at the end of a game: the missed items to review and the way on.
pub(super) fn debrief_actions(missed: &[Uid], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if !missed.is_empty()
            && kit::primary_button(ui, &format!("Drill missed items ({})", missed.len()))
                .on_hover_text("Starts a targeted PracticeOnly Flip drill for missed items.")
                .clicked()
        {
            send(out, Phase2Msg::DrillMissed(missed.to_vec()));
        }
        if kit::quiet_button(ui, "Back to setup")
            .on_hover_text("Returns to rehearsal setup.")
            .clicked()
        {
            send(out, Phase2Msg::Close);
        }
    });
}
