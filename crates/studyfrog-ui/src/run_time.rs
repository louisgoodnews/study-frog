//! How a run is described in words: its pacing, the time it used and the answers a minute. Pure.

use studyfrog_core::pacing::Pacing;
use studyfrog_service::run_history::answers_per_minute;

use crate::run_clock::mmss;
use crate::view::help::{tr, tr_args};

/// "Countdown of 10:00", "Count up" or "No clock".
pub fn pacing_text(p: Pacing) -> String {
    match p {
        Pacing::Free => tr("setup-pacing-free"),
        Pacing::CountUp => tr("setup-pacing-count-up"),
        Pacing::Countdown(s) => tr_args("setup-pacing-countdown-of", &[("time", &mmss(s * 1000))]),
    }
}

/// "Countdown of 10:00, used 09:42, 12.4 answers a minute".
pub fn run_line(p: Pacing, used_ms: u32, rated: u32) -> String {
    let pacing = pacing_text(p);
    let used = mmss(used_ms);
    match answers_per_minute(rated, used_ms) {
        Some(r) => {
            let rate = format!("{r:.1}");
            tr_args(
                "ui-misc-run-time-line-rate",
                &[("pacing", &pacing), ("used", &used), ("rate", &rate)],
            )
        }
        None => tr_args(
            "ui-misc-run-time-line",
            &[("pacing", &pacing), ("used", &used)],
        ),
    }
}
