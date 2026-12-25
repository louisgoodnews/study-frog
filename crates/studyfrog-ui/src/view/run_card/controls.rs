//! The controls of the rehearsal card: the rating and mark buttons, the paused panel and the score line.

use super::*;
use crate::view::help::{tr, tr_args, tr_lang};

/// Sends one rehearsal action as a message.
pub(super) fn act(out: &mut Vec<Msg>, action: Action) {
    out.push(Msg::Rehearsal(MsgRehearsal::RunAction(action)));
}

/// The four rating buttons, with their Fluent keys and shortcuts, from Again to Easy.
pub(crate) const RATINGS: [(Rating, &str, Key); 4] = [
    (Rating::Again, "ui-misc-rating-again", Key::Num1),
    (Rating::Hard, "ui-misc-rating-hard", Key::Num2),
    (Rating::Good, "ui-misc-rating-good", Key::Num3),
    (Rating::Easy, "ui-misc-rating-easy", Key::Num4),
];

/// The three difficulty marks offered for an item, with their Fluent keys and shortcuts.
pub(crate) const MARKS: [(Difficulty, &str, Key); 3] = [
    (Difficulty::Easy, "ui-misc-mark-easy", Key::E),
    (Difficulty::Medium, "ui-misc-mark-medium", Key::M),
    (Difficulty::Difficult, "ui-misc-mark-difficult", Key::D),
];

/// The Paused panel, shown while the timer is stopped, with a button to resume.
pub(crate) fn paused(ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(12.0);
    ui.heading(tr("ui-misc-run-paused"));
    ui.label(tr("ui-misc-run-paused-desc"));
    ui.add_space(8.0);
    if kit::primary_button(ui, &tr("ui-misc-run-resume"))
        .on_hover_text(tr("ui-misc-run-resume-hint"))
        .clicked()
    {
        act(out, Action::Resume);
    }
}

/// Four equal buttons, coloured from "again" to "easy"; the suggested one is filled stronger.
pub(super) fn rating_buttons(
    run: &RunView,
    lang: &crate::model::ui_language::LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let p = palette_of(ui);
    let colors = [p.danger, p.warning, p.success, p.accent];
    let suggested = run.scored.as_ref().map(|s| s.rating);
    let line_size = crate::typo::body_size(ui);
    let text_height = ui.text_style_height(&TextStyle::Body);
    let previous = current_item(&run.session)
        .and_then(|uid| run.content.get(&uid))
        .and_then(|c| c.previous);
    ui.columns(4, |cols| {
        for (i, (rating, key, _)) in RATINGS.into_iter().enumerate() {
            let (c, strong) = (colors[i], suggested == Some(rating));
            let line = match super::hint::saved_line(run, lang, rating) {
                Some(saved) => Some(RichText::new(saved).size(line_size).color(p.text).strong()),
                None => last_time_line(&p, previous, rating, line_size),
            };
            if let Some(text) = line {
                cols[i].add(egui::Label::new(text).truncate());
            } else {
                cols[i].allocate_exact_size(vec2(0.0, text_height), Sense::hover());
            }
            let fg = if strong { p.on_accent } else { p.text };
            let fill = if strong { c } else { tint(c, 24) };
            let label = tr_lang(lang, key);
            let button = Button::new(RichText::new(label).color(fg).strong())
                .fill(fill)
                .stroke(Stroke::new(if strong { 2.0 } else { 1.0 }, c))
                .min_size(vec2(cols[i].available_width(), 46.0));
            if cols[i]
                .add(button)
                .on_hover_text(crate::view::tips::rating(i))
                .clicked()
            {
                act(out, Action::Rate(rating));
            }
        }
    });
}

/// The line that says how a typed answer compared with the model answer, and the key points missed.
pub(super) fn score_line(scored: &crate::run_state::Scored, ui: &mut egui::Ui) {
    use studyfrog_slm::score::Verdict;
    if crate::view::grade_line::choice_line(scored, ui) {
        return;
    }
    let verdict_key = match scored.score.verdict {
        Verdict::Correct => "ui-misc-score-correct",
        Verdict::Partial => "ui-misc-score-partial",
        Verdict::Incorrect => "ui-misc-score-incorrect",
    };
    let verdict = tr(verdict_key);
    let pct = format!("{:.0}", scored.score.value * 100.0);
    let rating = tr(match scored.rating {
        Rating::Again => "rating-again",
        Rating::Hard => "rating-hard",
        Rating::Good => "rating-good",
        Rating::Easy => "rating-easy",
    });
    ui.label(tr_args(
        "ui-misc-score-line",
        &[("pct", &pct), ("verdict", &verdict), ("rating", &rating)],
    ));
    ui.weak(tr_args(
        "ui-misc-score-engine",
        &[("engine", &scored.engine)],
    ));
    let missed = scored.score.rubric_hits.iter().filter(|h| !**h).count();
    if missed > 0 {
        let count = missed.to_string();
        ui.label(tr_args("ui-misc-score-missed", &[("count", &count)]));
    }
}
