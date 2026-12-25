use super::*;
use crate::model::ui_language::LangState;
use crate::view::games::{lang_text as lt, lang_text_args as lta};

/// Draws the completed Match debrief: mastery card, anti-farming nudge, confusions, and actions.
pub(in super::super) fn draw(
    state: &State,
    ms: &MatchUiState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    p: &Palette,
) {
    let lang = &state.lang;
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
                    RichText::new(lt(lang, "games-match-complete"))
                        .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                        .color(p.success)
                        .strong(),
                );
                ui.add_space(8.0);
                super::super::games::draw_unlock_reveal(state, ui, out);
                result_card(lang, ms, &debrief, p, ui);
                nudge_banner(lang, ms, &debrief, has_due_in_pool, ui, out);
                ui.add_space(12.0);
                debrief_breakdown(ms, &debrief, p, ui);
                ui.add_space(16.0);
                actions(ms, ui, out);
                ui.add_space(12.0);
            });
        });
}

/// Draws the card of a finished match: first-try accuracy, time, mismatches, best streak and the due or weak pairs.
pub(in super::super) fn result_card(
    lang: &LangState,
    ms: &MatchUiState,
    debrief: &MatchDebrief,
    p: &Palette,
    ui: &mut egui::Ui,
) {
    let score = compute_match_score(&ms.session);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let acc_color = if debrief.missed_pair_ids.is_empty() {
            p.success
        } else {
            p.accent
        };
        let pct = format!("{:.0}", debrief.first_try_accuracy_pct);
        let clean = debrief.clean_count.to_string();
        let total = debrief.total_pairs.to_string();
        ui.label(
            RichText::new(lta(
                lang,
                "games-match-accuracy",
                &[("pct", &pct), ("clean", &clean), ("total", &total)],
            ))
            .size(crate::typo::size(ui, crate::typo::Tier::Heading))
            .color(acc_color)
            .strong(),
        );
        ui.add_space(8.0);
        let time = format_match_time(ms.session.elapsed_ms);
        let mismatches = ms.session.mismatches.to_string();
        let best_st = ms.session.best_streak.to_string();
        ui.label(lta(
            lang,
            "games-match-stats",
            &[
                ("time", &time),
                ("mismatches", &mismatches),
                ("best", &best_st),
            ],
        ));
        if !ms.round_entries.is_empty() {
            let due = debrief.due_or_weak_count.to_string();
            ui.label(lta(
                lang,
                "games-match-due-pairs",
                &[("due", &due), ("total", &total)],
            ));
        }
        ui.add_space(4.0);
        let sc = score.to_string();
        let best = ms.high_score.max(score).to_string();
        ui.label(
            RichText::new(lta(
                lang,
                "games-match-points",
                &[("score", &sc), ("best", &best)],
            ))
            .size(crate::typo::size(ui, crate::typo::Tier::Caption))
            .color(p.text_weak),
        );
    });
}

/// Draws the mastery hint with a button to switch to due items first, when a hint applies.
pub(in super::super) fn nudge_banner(
    lang: &LangState,
    ms: &MatchUiState,
    debrief: &MatchDebrief,
    has_due_in_pool: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let Some(msg) = mastery_nudge(debrief, has_due_in_pool) else {
        return;
    };
    let p = crate::theme::palette_of(ui);
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(msg).color(p.text_weak));
        if ms.filter == MatchFilter::All
            && has_due_in_pool
            && kit::quiet_button(ui, &lt(lang, "games-match-switch-due"))
                .on_hover_text(lt(lang, "games-match-switch-due-hint"))
                .clicked()
        {
            out.push(Msg::Match(MatchMsg::SetFilter(MatchFilter::DueFirst)));
        }
    });
}

/// Returns the prompt and answer of a pair, taken from the round or else from the pair source.
pub(in super::super) fn pair_labels(ms: &MatchUiState, pair_id: usize) -> Option<(&str, &str)> {
    if let Some(entry) = ms.round_entries.get(pair_id) {
        return Some((entry.prompt.as_str(), entry.answer.as_str()));
    }
    ms.pairs_source
        .get(pair_id)
        .map(|(prompt, answer)| (prompt.as_str(), answer.as_str()))
}
