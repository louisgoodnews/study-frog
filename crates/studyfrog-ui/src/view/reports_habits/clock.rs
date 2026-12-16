//! The clock section of the Habits tab: the best and worst hours and weekdays, and the threshold choice.

use super::*;

/// The English names of the weekdays, Monday first, matching the day index of the chronotype report.
const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// The thresholds offered for the peak and trough.
pub const THRESHOLDS: [u32; 4] = [5, 10, 20, 50];

/// The detail text of one clock bucket: its review count, median answer time and, when known, the 90 % time.
fn clock_detail(b: &ClockBucket) -> String {
    let p90 = b.p90_ms.map_or(String::new(), |m| {
        format!(", 90 % under {:.1} s", f64::from(m) / 1000.0)
    });
    format!("of {}, {}{p90}", b.reviews, seconds(b.median_ms))
}

/// One row of the hourly or weekday bars: the recall rate as a fraction, its text and its detail.
fn clock_row(label: String, b: &ClockBucket) -> DetailRow {
    let r = rate(b.reviews, b.recalled);
    DetailRow {
        label,
        fraction: r,
        value: percent(r),
        detail: clock_detail(b),
    }
}

/// The row of minimum review counts an hour needs before it is recommended, with the chosen one selected.
fn threshold(min: u32, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Reviews an hour needs before it is recommended:");
        for n in THRESHOLDS {
            if ui.selectable_label(min == n, n.to_string()).clicked() {
                out.push(Msg::Explorer(ExplorerMsg::MinBucket(n)));
            }
        }
    });
}

/// The clock section: the peak and trough hours and weekdays, with the bars for each hour.
pub(super) fn clock(c: &ChronotypeReport, min: u32, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    kit::section(ui, "When you remember best");
    ui.weak("Recall and time to answer by the local hour of the review.");
    threshold(min, ui, out);
    match (&c.peak, &c.trough) {
        (Some(p), trough) => {
            ui.label(format!("Your recall is highest {}.", window_text(p)));
            match trough {
                Some(t) => ui.label(format!("It is lowest {}.", window_text(t))),
                None => {
                    ui.label("No other two hours in a row have enough reviews to name a low point.")
                }
            };
        }
        (None, _) => {
            ui.label(format!(
                "Not enough reviews yet: two hours in a row need {min} reviews each before one is recommended."
            ));
        }
    };
    let rows: Vec<DetailRow> = c
        .hours
        .iter()
        .enumerate()
        .filter(|(_, b)| b.reviews > 0)
        .map(|(h, b)| clock_row(format!("{h:02}:00"), b))
        .collect();
    detail_rows(ui, "reports-hours", &rows);
    weekdays(c, ui);
}

/// The By weekday section: the best and weakest weekday, and a bar for each day with reviews.
fn weekdays(c: &ChronotypeReport, ui: &mut egui::Ui) {
    kit::section(ui, "By weekday");
    if let (Some(b), Some(w)) = (c.best_weekday, c.worst_weekday) {
        ui.label(format!(
            "Best on {}, weakest on {}.",
            WEEKDAYS[b], WEEKDAYS[w]
        ));
    }
    let rows: Vec<DetailRow> = c
        .weekdays
        .iter()
        .enumerate()
        .filter(|(_, b)| b.reviews > 0)
        .map(|(d, b)| clock_row(WEEKDAYS[d].to_owned(), b))
        .collect();
    if rows.is_empty() {
        ui.label("No reviews yet.");
    }
    detail_rows(ui, "reports-weekdays", &rows);
}
