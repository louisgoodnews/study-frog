//! The names and colours of ratings, marks and verdicts on the end-of-run screen.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use super::*;
use crate::view::help::tr;

/// Interns a dynamically translated label into a bounded static cache (capped at 256 entries).
fn intern_static(text: String) -> &'static str {
    static CACHE: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let lock = CACHE.get_or_init(|| Mutex::new(HashSet::new()));
    let mut set = lock.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&existing) = set.get(text.as_str()) {
        return existing;
    }
    if set.len() < 256 {
        let leaked: &'static str = Box::leak(text.into_boxed_str());
        set.insert(leaked);
        return leaked;
    }
    ""
}

/// The name of a rating, such as Good.
pub(crate) fn rating_name(r: Rating) -> &'static str {
    intern_static(tr(match r {
        Rating::Again => "rating-again",
        Rating::Hard => "rating-hard",
        Rating::Good => "rating-good",
        Rating::Easy => "rating-easy",
    }))
}

/// The name of an item's mark, or a dash when it has none.
pub(crate) fn mark_name(d: Option<Difficulty>) -> String {
    match d {
        None => "-".to_owned(),
        Some(Difficulty::Easy) => tr("ui-items-mark-word-easy"),
        Some(Difficulty::Medium) => tr("ui-items-mark-word-medium"),
        Some(Difficulty::Difficult) => tr("ui-items-mark-word-difficult"),
    }
}

/// The text of a verdict: Correct, Partly right or Not quite.
pub(crate) fn verdict_label(v: Verdict) -> &'static str {
    intern_static(tr(match v {
        Verdict::Correct => "ui-misc-score-correct",
        Verdict::Partial => "ui-misc-score-partial",
        Verdict::Incorrect => "ui-misc-score-incorrect",
    }))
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
