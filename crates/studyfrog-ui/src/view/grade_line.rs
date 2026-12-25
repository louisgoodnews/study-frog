//! The grade line of a choice answer: the credit it earned, the rule that gave it and the suggested
//! rating (STORY-0231).

use eframe::egui::Ui;
use studyfrog_core::review::Rating;
use studyfrog_service::choice::choice_rule_text;

use crate::run_state::Scored;
use crate::view::help::{tr, tr_args};

/// Localised name of a rating.
fn rating_name(rating: Rating) -> String {
    let key = match rating {
        Rating::Again => "rating-again",
        Rating::Hard => "rating-hard",
        Rating::Good => "rating-good",
        Rating::Easy => "rating-easy",
    };
    tr(key)
}

/// Show the grade line of a choice answer and return true; other answers leave `ui` untouched and
/// return false.
pub fn choice_line(scored: &Scored, ui: &mut Ui) -> bool {
    let Some(rule) = choice_rule_text(&scored.engine) else {
        return false;
    };
    let pct = format!("{:.0}", scored.score.value * 100.0);
    let rating = rating_name(scored.rating);
    ui.label(tr_args(
        "ui-misc-grade-choice-line",
        &[("pct", &pct), ("rule", rule), ("rating", &rating)],
    ));
    true
}
