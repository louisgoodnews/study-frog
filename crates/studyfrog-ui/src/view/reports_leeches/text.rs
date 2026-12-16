//! The plain-language reasons and facts of a leech row.

use super::*;

/// The plain words for one leech reason.
pub(super) fn reason(r: LeechReason) -> &'static str {
    match r {
        LeechReason::RepeatedLapses => "forgotten again and again",
        LeechReason::StruggleStreak => "hard or forgotten several times in a row",
        LeechReason::HighLatencyBurden => "takes far longer than the stack's other items",
        LeechReason::StagnantStability => "many reviews, still a short memory",
    }
}

/// The line of figures under a leech: lapses, reviews, streak, and the time and stability figures when known.
pub(super) fn facts(r: &LeechRow) -> String {
    let l = &r.leech;
    let burden = l.time_burden.map_or(String::new(), |b| {
        format!(", {b:.1} times the stack's usual time")
    });
    let stability = l.efficiency.map_or(String::new(), |e| {
        format!(", {:.1} days of stability per review", e)
    });
    format!(
        "{} lapse(s), {} review(s), {} hard or forgotten in a row{burden}{stability}",
        l.lapses, l.reviews, l.streak
    )
}
