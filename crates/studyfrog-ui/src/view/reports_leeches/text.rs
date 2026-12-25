//! The plain-language reasons and facts of a leech row.

use super::*;
use crate::view::reports::i18n::{ui_text, ui_text_args};

/// The plain words for one leech reason.
pub(super) fn reason(r: LeechReason) -> String {
    ui_text(match r {
        LeechReason::RepeatedLapses => "reports-leech-reason-lapses",
        LeechReason::StruggleStreak => "reports-leech-reason-streak",
        LeechReason::HighLatencyBurden => "reports-leech-reason-latency",
        LeechReason::StagnantStability => "reports-leech-reason-stability",
    })
}

/// The line of figures under a leech: lapses, reviews, streak, and the time and stability figures when known.
pub(super) fn facts(r: &LeechRow) -> String {
    let l = &r.leech;
    let lapses = l.lapses.to_string();
    let reviews = l.reviews.to_string();
    let streak = l.streak.to_string();
    let mut parts = vec![ui_text_args(
        "reports-leech-facts",
        &[
            ("lapses", &lapses),
            ("reviews", &reviews),
            ("streak", &streak),
        ],
    )];
    if let Some(b) = l.time_burden {
        let factor = format!("{b:.1}");
        parts.push(ui_text_args("reports-leech-burden", &[("factor", &factor)]));
    }
    if let Some(e) = l.efficiency {
        let days = format!("{e:.1}");
        parts.push(ui_text_args("reports-leech-stability", &[("days", &days)]));
    }
    parts.join(", ")
}
