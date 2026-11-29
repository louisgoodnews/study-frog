//! Calm mastery-first debrief summary for completed Match Mode rounds (Increment 1).
//!
//! Complies with Invariant P1 (no inherent impls) and `docs/specs/ui-calm.md`.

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

fn nudge_banner(
    ms: &MatchUiState,
    debrief: &MatchDebrief,
    has_due_in_pool: bool,
    p: &Palette,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let Some(msg) = mastery_nudge(debrief, has_due_in_pool) else {
        return;
    };
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(msg).color(p.text_weak));
        if ms.filter == MatchFilter::All
            && has_due_in_pool
            && kit::quiet_button(ui, "Switch to Due first")
                .on_hover_text("Prioritizes due and low-familiarity items in Match mode.")
                .clicked()
        {
            out.push(Msg::Match(MatchMsg::SetFilter(MatchFilter::DueFirst)));
        }
    });
}

fn pair_labels(ms: &MatchUiState, pair_id: usize) -> Option<(&str, &str)> {
    if let Some(entry) = ms.round_entries.get(pair_id) {
        return Some((entry.prompt.as_str(), entry.answer.as_str()));
    }
    ms.pairs_source
        .get(pair_id)
        .map(|(prompt, answer)| (prompt.as_str(), answer.as_str()))
}

fn draw_pair_confusions(
    ms: &MatchUiState,
    debrief: &MatchDebrief,
    pair_id: usize,
    p: &Palette,
    ui: &mut egui::Ui,
) {
    for c in &debrief.confusions {
        let other_id = if c.pair_a == pair_id {
            c.pair_b
        } else if c.pair_b == pair_id {
            c.pair_a
        } else {
            continue;
        };
        let other_prompt = pair_labels(ms, other_id).map_or("unknown pair", |(prompt, _)| prompt);
        ui.label(
            RichText::new(format!("  Confused with: {other_prompt} ({}x)", c.count))
                .size(crate::typo::size(ui, crate::typo::Tier::Caption))
                .color(p.text_weak),
        );
    }
}

fn debrief_breakdown(ms: &MatchUiState, debrief: &MatchDebrief, p: &Palette, ui: &mut egui::Ui) {
    kit::group(ui, "Round review", |ui| {
        if debrief.missed_pair_ids.is_empty() {
            ui.label(RichText::new("All pairs matched on the first try.").color(p.success));
            return;
        }
        for &pair_id in &debrief.missed_pair_ids {
            if let Some((prompt, answer)) = pair_labels(ms, pair_id) {
                ui.label(RichText::new(format!("{prompt} -> {answer}")).strong());
            }
            draw_pair_confusions(ms, debrief, pair_id, p, ui);
            ui.add_space(4.0);
        }
    });
}

fn actions(ms: &MatchUiState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let missed_uids = missed_drill_uids(ms);
    ui.horizontal_wrapped(|ui| {
        if !missed_uids.is_empty() {
            let label = format!("Drill missed items ({})", missed_uids.len());
            if kit::primary_button(ui, &label)
                .on_hover_text(
                    "Starts a practice-only active recall drill on the items missed in this round.",
                )
                .clicked()
            {
                out.push(Msg::Match(MatchMsg::DrillMissed));
            }
            if ui
                .button("New round")
                .on_hover_text("Deals a fresh set of pairs from the selected scope.")
                .clicked()
            {
                out.push(Msg::Match(MatchMsg::NewRound));
            }
        } else if kit::primary_button(ui, "New round")
            .on_hover_text("Deals a fresh set of pairs from the selected scope.")
            .clicked()
        {
            out.push(Msg::Match(MatchMsg::NewRound));
        }
        if ui
            .button("Play Again")
            .on_hover_text("Reshuffles and replays the same round.")
            .clicked()
        {
            out.push(Msg::Match(MatchMsg::Restart));
        }
        if ui
            .button("Done")
            .on_hover_text("Leaves Match mode.")
            .clicked()
        {
            out.push(Msg::Match(MatchMsg::Leave));
        }
    });
}
