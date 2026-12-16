//! Turns a familiarity value into a percent, and the inputs behind one item's value into words.

use studyfrog_core::time::UnixMs;
use studyfrog_report::familiarity::{FamContext, FamEvent};

/// Milliseconds in one day, used to turn Unix times into whole days.
const DAY_MS: i64 = 86_400_000;

/// Rounds a familiarity value in 0 to 1 to a percent in 0 to 100.
pub(crate) fn percent(v: f32) -> u8 {
    (v * 100.0).round().clamp(0.0, 100.0) as u8
}

/// Describes in words the inputs behind one item's value: its ratings, its views, its exam and whether it is finished.
pub(crate) fn drivers(events: &[FamEvent], ctx: &FamContext, now: UnixMs) -> String {
    let ratings: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            FamEvent::Rating { at, rating, .. } => Some((*at, *rating)),
            _ => None,
        })
        .collect();
    let views = events
        .iter()
        .filter(|e| matches!(e, FamEvent::View { .. }))
        .count();
    let mut parts = Vec::new();
    if let Some((when, rating)) = ratings.iter().max_by_key(|(t, _)| *t) {
        let ago = (now.0 - when.0).div_euclid(DAY_MS);
        let last = format!("{rating:?}").to_lowercase();
        parts.push(format!(
            "{} rating(s), the last {last} {ago} day(s) ago",
            ratings.len()
        ));
    }
    if views > 0 {
        parts.push(format!("{views} view(s)"));
    }
    if let Some(exam) = ctx.exam.filter(|e| e.0 >= now.0) {
        parts.push(format!(
            "exam in {} day(s)",
            (exam.0 - now.0).div_euclid(DAY_MS)
        ));
    }
    if ctx.done {
        parts.push("finished, so it does not fall".to_owned());
    }
    parts.join("; ")
}
