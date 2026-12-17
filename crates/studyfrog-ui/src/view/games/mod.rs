//! Phase 2 serious-game and Initial Learning UI views (`EPIC-079`, `EPIC-080`).

mod bio;
mod companion;
mod encode_gate;
mod modes;
mod quiz_grid;

pub use bio::{draw_bio_checkin, draw_bio_report};
pub use companion::{draw_companion_card, draw_unlock_reveal};

use eframe::egui;

use crate::msg::Msg;
use crate::setup::games::{Phase2Kind, Phase2Msg, Phase2Session};
use crate::state::State;
use crate::view::kit;

/// Pushes a phase-two game message onto the output.
fn send(out: &mut Vec<Msg>, m: Phase2Msg) {
    out.push(Msg::Phase2(m));
}

/// Draw the active Phase 2 mode when one is open, returning `true` if handled.
pub fn draw_active(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) -> bool {
    let Some(session) = &state.rehearse.phase2 else {
        return false;
    };
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            kit::column(ui, kit::READING_WIDTH, |ui| match session.as_ref() {
                Phase2Session::Encode(s) => encode_gate::draw(s, ui, out),
                Phase2Session::Survival(s) => modes::draw_survival(s, ui, out),
                Phase2Session::Sequence(s) => modes::draw_sequence(s, ui, out),
                Phase2Session::QuizGrid(s) => quiz_grid::draw_quiz_grid(s, ui, out),
            });
        });
    true
}

/// Draw the Phase 2 serious-game and Initial Learning launch row in Rehearsal Step 2 (`How`).
pub fn draw_setup_buttons(ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for (kind, label, tip) in [
            (
                Phase2Kind::EncodeGate,
                "Initial Learning (Encode)",
                "Scaffolds unseen or low-familiarity items with worked cues, then checks recall at a gate (PracticeOnly).",
            ),
            (
                Phase2Kind::Survival,
                "Survival (3 Hearts)",
                "Due-prioritized streak run with 3 hearts and a targeted debrief for missed items.",
            ),
            (
                Phase2Kind::Sequence,
                "Sequence Order",
                "Reorder shuffled due items into their canonical progression and drill any misses.",
            ),
            (
                Phase2Kind::QuizGrid,
                "Quiz Grid",
                "Pick stack categories across 100-300 point tiers prioritized by due status.",
            ),
        ] {
            if kit::quiet_button(ui, label).on_hover_text(tip).clicked() {
                send(out, Phase2Msg::Start(kind));
            }
        }
        if kit::quiet_button(ui, "Check Blitz readiness")
            .on_hover_text("Checks whether enough learned items exist for timed Blitz (Guardrail G2 excludes unseen items).")
            .clicked()
        {
            send(out, Phase2Msg::CheckBlitz);
        }
    });
}
