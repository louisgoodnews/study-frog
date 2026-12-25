use super::*;
use crate::view::games::{ui_text, ui_text_args};

/// Draws a line for each confusion involving the pair, naming the other prompt and how often the two were mixed up.
pub(in super::super) fn draw_pair_confusions(
    ms: &MatchUiState,
    debrief: &MatchDebrief,
    pair_id: usize,
    p: &Palette,
    ui: &mut egui::Ui,
) {
    let unknown = ui_text("games-match-unknown-pair");
    for c in &debrief.confusions {
        let other_id = if c.pair_a == pair_id {
            c.pair_b
        } else if c.pair_b == pair_id {
            c.pair_a
        } else {
            continue;
        };
        let other_prompt = pair_labels(ms, other_id).map_or(unknown.as_str(), |(prompt, _)| prompt);
        let cnt = c.count.to_string();
        let line = ui_text_args(
            "games-match-confused-with",
            &[("prompt", other_prompt), ("count", &cnt)],
        );
        ui.label(
            RichText::new(format!("  {line}"))
                .size(crate::typo::size(ui, crate::typo::Tier::Caption))
                .color(p.text_weak),
        );
    }
}

/// Draws the round review: the pairs missed on the first try with their confusions, or a note that all pairs matched.
pub(in super::super) fn debrief_breakdown(
    ms: &MatchUiState,
    debrief: &MatchDebrief,
    p: &Palette,
    ui: &mut egui::Ui,
) {
    kit::group(ui, &ui_text("games-match-round-review"), |ui| {
        if debrief.missed_pair_ids.is_empty() {
            ui.label(RichText::new(ui_text("games-match-all-clean")).color(p.success));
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

/// Draws the buttons under a finished match: drill the missed items when there are any, a new round, and play again.
pub(in super::super) fn actions(ms: &MatchUiState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let missed_uids = missed_drill_uids(ms);
    let new_round_lbl = ui_text("games-new-round");
    let new_round_tip = ui_text("games-new-round-hint");
    ui.horizontal_wrapped(|ui| {
        if !missed_uids.is_empty() {
            let count = missed_uids.len().to_string();
            let label = ui_text_args("games-drill-missed", &[("count", &count)]);
            if kit::primary_button(ui, &label)
                .on_hover_text(ui_text("games-match-drill-hint"))
                .clicked()
            {
                out.push(Msg::Match(MatchMsg::DrillMissed));
            }
            if ui
                .button(&new_round_lbl)
                .on_hover_text(&new_round_tip)
                .clicked()
            {
                out.push(Msg::Match(MatchMsg::NewRound));
            }
        } else if kit::primary_button(ui, &new_round_lbl)
            .on_hover_text(&new_round_tip)
            .clicked()
        {
            out.push(Msg::Match(MatchMsg::NewRound));
        }
        if ui
            .button(ui_text("games-match-play-again"))
            .on_hover_text(ui_text("games-match-play-again-hint"))
            .clicked()
        {
            out.push(Msg::Match(MatchMsg::Restart));
        }
        if ui
            .button(ui_text("games-match-done"))
            .on_hover_text(ui_text("games-match-exit-hint"))
            .clicked()
        {
            out.push(Msg::Match(MatchMsg::Leave));
        }
    });
}
