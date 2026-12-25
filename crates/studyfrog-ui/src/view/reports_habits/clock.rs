//! The clock section of the Habits tab: the best and worst hours and weekdays, and the threshold choice.

use super::*;
use crate::model::ui_language::LangState;
use crate::view::reports::i18n::{text, text_args};

/// The catalogue keys for the weekdays, Monday first, matching the day index of the chronotype report.
const WEEKDAY_KEYS: [&str; 7] = [
    "reports-weekday-0",
    "reports-weekday-1",
    "reports-weekday-2",
    "reports-weekday-3",
    "reports-weekday-4",
    "reports-weekday-5",
    "reports-weekday-6",
];

/// The thresholds offered for the peak and trough.
pub const THRESHOLDS: [u32; 4] = [5, 10, 20, 50];

/// The detail text of one clock bucket: its review count, median answer time and, when known, the 90 % time.
fn clock_detail(b: &ClockBucket, lang: &LangState) -> String {
    let reviews = b.reviews.to_string();
    let median = seconds(b.median_ms);
    match b.p90_ms {
        Some(m) => {
            let p90 = format!("{:.1}", f64::from(m) / 1000.0);
            text_args(
                lang,
                "reports-habits-detail-p90",
                &[("reviews", &reviews), ("median", &median), ("p90", &p90)],
            )
        }
        None => text_args(
            lang,
            "reports-habits-detail",
            &[("reviews", &reviews), ("median", &median)],
        ),
    }
}

/// One row of the hourly or weekday bars: the recall rate as a fraction, its text and its detail.
fn clock_row(label: String, b: &ClockBucket, lang: &LangState) -> DetailRow {
    let r = rate(b.reviews, b.recalled);
    DetailRow {
        label,
        fraction: r,
        value: percent(r),
        detail: clock_detail(b, lang),
    }
}

/// The row of minimum review counts an hour needs before it is recommended, with the chosen one selected.
fn threshold(min: u32, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(text(lang, "reports-habits-threshold"));
        for n in THRESHOLDS {
            if ui.selectable_label(min == n, n.to_string()).clicked() {
                out.push(Msg::Explorer(ExplorerMsg::MinBucket(n)));
            }
        }
    });
}

/// The clock section: the peak and trough hours and weekdays, with the bars for each hour.
pub(super) fn clock(
    c: &ChronotypeReport,
    min: u32,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    kit::section(ui, &text(lang, "reports-habits-clock-heading"));
    ui.weak(text(lang, "reports-habits-clock-desc"));
    threshold(min, lang, ui, out);
    match (&c.peak, &c.trough) {
        (Some(p), trough) => {
            let win = window_text(p);
            ui.label(text_args(lang, "reports-habits-peak", &[("window", &win)]));
            match trough {
                Some(t) => {
                    let twin = window_text(t);
                    ui.label(text_args(
                        lang,
                        "reports-habits-trough",
                        &[("window", &twin)],
                    ))
                }
                None => ui.label(text(lang, "reports-habits-no-trough")),
            };
        }
        (None, _) => {
            let min_s = min.to_string();
            ui.label(text_args(
                lang,
                "reports-habits-not-enough",
                &[("min", &min_s)],
            ));
        }
    };
    let rows: Vec<DetailRow> = c
        .hours
        .iter()
        .enumerate()
        .filter(|(_, b)| b.reviews > 0)
        .map(|(h, b)| clock_row(format!("{h:02}:00"), b, lang))
        .collect();
    detail_rows(ui, "reports-hours", &rows);
    weekdays(c, lang, ui);
}

/// The By weekday section: the best and weakest weekday, and a bar for each day with reviews.
fn weekdays(c: &ChronotypeReport, lang: &LangState, ui: &mut egui::Ui) {
    kit::section(ui, &text(lang, "reports-habits-by-weekday"));
    if let (Some(b), Some(w)) = (c.best_weekday, c.worst_weekday) {
        let best = text(lang, WEEKDAY_KEYS[b]);
        let worst = text(lang, WEEKDAY_KEYS[w]);
        ui.label(text_args(
            lang,
            "reports-habits-weekday-summary",
            &[("best", &best), ("worst", &worst)],
        ));
    }
    let rows: Vec<DetailRow> = c
        .weekdays
        .iter()
        .enumerate()
        .filter(|(_, b)| b.reviews > 0)
        .map(|(d, b)| clock_row(text(lang, WEEKDAY_KEYS[d]).into_owned(), b, lang))
        .collect();
    if rows.is_empty() {
        ui.label(text(lang, "reports-no-reviews"));
    }
    detail_rows(ui, "reports-weekdays", &rows);
}
