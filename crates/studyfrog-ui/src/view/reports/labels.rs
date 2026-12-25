//! The axis labels of the report bars: answer-time bins and forecast days.

use studyfrog_report::latency::EDGES_MS;

use super::i18n::{ui_text, ui_text_args, ui_text_count};

/// The label of an answer-time bin: `under 2 s`, `2-4 s`, or `10 s or more` for the last one.
pub(super) fn bin_label(i: usize) -> String {
    let s = |ms: u32| (ms / 1000).to_string();
    match i {
        0 => ui_text_args("reports-latency-bin-under", &[("s", &s(EDGES_MS[0]))]),
        i if i == EDGES_MS.len() => {
            ui_text_args("reports-latency-bin-more", &[("s", &s(EDGES_MS[i - 1]))])
        }
        i => ui_text_args(
            "reports-latency-bin-range",
            &[
                ("from", &s(EDGES_MS[i - 1])),
                ("to", &s(EDGES_MS[i])),
            ],
        ),
    }
}

/// The label of a forecast day: `Today`, `Tomorrow`, or `In N days`.
pub(super) fn day_label(i: usize) -> String {
    match i {
        0 => ui_text("reports-forecast-today"),
        1 => ui_text("reports-forecast-tomorrow"),
        i => ui_text_count("reports-forecast-in-days", "n", i, &[]),
    }
}
