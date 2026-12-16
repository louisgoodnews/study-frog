//! The names and colours of ratings, marks and verdicts on the end-of-run screen.

use super::*;

/// The name of a rating, such as Good.
pub(crate) fn rating_name(r: Rating) -> &'static str {
    match r {
        Rating::Again => "Again",
        Rating::Hard => "Hard",
        Rating::Good => "Good",
        Rating::Easy => "Easy",
    }
}

/// The name of an item's mark, or a dash when it has none.
pub(crate) fn mark_name(d: Option<Difficulty>) -> String {
    d.map_or_else(|| "-".to_owned(), |d| difficulty_name(d).to_owned())
}

/// The text of a verdict: Correct, Partly right or Not quite.
pub(crate) fn verdict_label(v: Verdict) -> &'static str {
    match v {
        Verdict::Correct => "Correct",
        Verdict::Partial => "Partly right",
        Verdict::Incorrect => "Not quite",
    }
}

/// The colour of a verdict: success for correct, warning for partly right, danger for not quite.
pub(crate) fn verdict_color(p: &crate::theme::Palette, v: Verdict) -> egui::Color32 {
    match v {
        Verdict::Correct => p.success,
        Verdict::Partial => p.warning,
        Verdict::Incorrect => p.danger,
    }
}

/// The name of an optional rating, or a dash when there is none.
pub(crate) fn rating_text(r: Option<Rating>) -> &'static str {
    r.map_or("-", rating_name)
}
