//! The axis labels of the report bars: answer-time bins and forecast days.

use studyfrog_report::latency::EDGES_MS;

/// The label of an answer-time bin: `under 2 s`, `2-4 s`, or `10 s or more` for the last one.
pub(super) fn bin_label(i: usize) -> String {
    let s = |ms: u32| ms / 1000;
    match i {
        0 => format!("under {} s", s(EDGES_MS[0])),
        i if i == EDGES_MS.len() => format!("{} s or more", s(EDGES_MS[i - 1])),
        i => format!("{}-{} s", s(EDGES_MS[i - 1]), s(EDGES_MS[i])),
    }
}

/// The label of a forecast day: `Today`, `Tomorrow`, or `In N days`.
pub(super) fn day_label(i: usize) -> String {
    match i {
        0 => "Today".to_owned(),
        1 => "Tomorrow".to_owned(),
        i => format!("In {i} days"),
    }
}
