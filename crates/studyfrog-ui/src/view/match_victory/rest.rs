use super::*;

/// Draws the mastery hint with a button to switch to due items first, when a hint applies.
pub(in crate::view::match_victory) fn nudge_banner(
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

/// Returns the prompt and answer of a pair, taken from the round or else from the pair source.
pub(in crate::view::match_victory) fn pair_labels(
    ms: &MatchUiState,
    pair_id: usize,
) -> Option<(&str, &str)> {
    if let Some(entry) = ms.round_entries.get(pair_id) {
        return Some((entry.prompt.as_str(), entry.answer.as_str()));
    }
    ms.pairs_source
        .get(pair_id)
        .map(|(prompt, answer)| (prompt.as_str(), answer.as_str()))
}

/// Draws a line for each confusion involving the pair, naming the other prompt and how often the two were mixed up.
pub(in crate::view::match_victory) fn draw_pair_confusions(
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

/// Draws the round review: the pairs missed on the first try with their confusions, or a note that all pairs matched.
pub(in crate::view::match_victory) fn debrief_breakdown(
    ms: &MatchUiState,
    debrief: &MatchDebrief,
    p: &Palette,
    ui: &mut egui::Ui,
) {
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

/// Draws the buttons under a finished match: drill the missed items when there are any, a new round, and play again.
pub(in crate::view::match_victory) fn actions(
    ms: &MatchUiState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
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
