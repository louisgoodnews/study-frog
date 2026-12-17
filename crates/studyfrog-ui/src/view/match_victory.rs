//! Calm mastery-first debrief summary for completed Match Mode rounds (Increment 1).
//!
//! Complies with Invariant P1 (no inherent impls) and `docs/specs/ui-calm.md`.
mod rest;
use rest::*;

use eframe::egui::{self, RichText};
use studyfrog_rehearsal::match_debrief::{MatchDebrief, mastery_nudge};
use studyfrog_rehearsal::match_mode::{compute_match_score, format_match_time};
use studyfrog_service::match_pairs::MatchFilter;

use crate::match_ui::debrief::{build_round_debrief, has_due_or_weak_in_pool, missed_drill_uids};
use crate::match_ui::{MatchMsg, MatchUiState};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::Palette;
use crate::view::{home_hero, kit};

/// Draws the completed Match debrief: mastery card, anti-farming nudge, confusions, and actions.
pub(super) fn draw(
    state: &State,
    ms: &MatchUiState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    p: &Palette,
) {
    let debrief = ms
        .debrief
        .clone()
        .unwrap_or_else(|| build_round_debrief(ms));
    let has_due_in_pool = has_due_or_weak_in_pool(ms);

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            kit::column(ui, kit::READING_WIDTH, |ui| {
                ui.add_space(12.0);
                ui.label(
                    RichText::new("Match Complete")
                        .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                        .color(p.success)
                        .strong(),
                );
                ui.add_space(8.0);
                super::games::draw_unlock_reveal(state, ui, out);
                result_card(ms, &debrief, p, ui);
                nudge_banner(ms, &debrief, has_due_in_pool, p, ui, out);
                ui.add_space(12.0);
                debrief_breakdown(ms, &debrief, p, ui);
                ui.add_space(16.0);
                actions(ms, ui, out);
                ui.add_space(12.0);
            });
        });
}

/// Draws the card of a finished match: first-try accuracy, time, mismatches, best streak and the due or weak pairs.
fn result_card(ms: &MatchUiState, debrief: &MatchDebrief, p: &Palette, ui: &mut egui::Ui) {
    let score = compute_match_score(&ms.session);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let acc_color = if debrief.missed_pair_ids.is_empty() {
            p.success
        } else {
            p.accent
        };
        ui.label(
            RichText::new(format!(
                "First-try accuracy: {:.0}% ({}/{} clean)",
                debrief.first_try_accuracy_pct, debrief.clean_count, debrief.total_pairs
            ))
            .size(crate::typo::size(ui, crate::typo::Tier::Heading))
            .color(acc_color)
            .strong(),
        );
        ui.add_space(8.0);
        ui.label(format!(
            "Time: {}   |   Mismatches: {}   |   Best Streak: {}x",
            format_match_time(ms.session.elapsed_ms),
            ms.session.mismatches,
            ms.session.best_streak
        ));
        if !ms.round_entries.is_empty() {
            ui.label(format!(
                "Due or low-familiarity pairs: {}/{}",
                debrief.due_or_weak_count, debrief.total_pairs
            ));
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "Points: {score} (session best: {})",
                ms.high_score.max(score)
            ))
            .size(crate::typo::size(ui, crate::typo::Tier::Caption))
            .color(p.text_weak),
        );
    });
}
