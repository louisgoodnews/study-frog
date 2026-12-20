//! The retention report of the memory tab: how often an item was recalled, by the time since its
//! previous review, as one bar per interval.
use eframe::egui;
use studyfrog_report::retention::{RetentionBucket, retention_rate};
use studyfrog_service::reports::ReportBundle;

use crate::view::home_hero;
use crate::view::kit::{self, BarRow};

/// The label of a retention interval: a single day, a range, or an open range such as `30+ days`.
pub(super) fn bucket_label(b: &RetentionBucket) -> String {
    match (b.from_days, b.to_days) {
        (f, t) if f == t => format!("{f} day{}", if f == 1 { "" } else { "s" }),
        (f, u32::MAX) => format!("{f}+ days"),
        (f, t) => format!("{f}-{t} days"),
    }
}

/// The retention section: its heading, a note on what it measures, and the bars of the intervals
/// that have reviews.
pub(super) fn retention(r: &ReportBundle, ui: &mut egui::Ui) {
    ui.add_space(8.0);
    kit::section(ui, "Retention");
    kit::reading(ui, |ui| {
        ui.weak("How often an item was recalled, by the time since its previous review.")
    });
    let rows: Vec<_> = r
        .retention
        .iter()
        .filter(|b| b.reviews > 0)
        .map(|b| {
            let rate = retention_rate(b).unwrap_or(0.0);
            BarRow {
                label: bucket_label(b),
                fraction: rate,
                text: format!("{:.0} % of {}", rate * 100.0, b.reviews),
                color: None,
            }
        })
        .collect();
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        kit::bar_rows(ui, "reports-retention", &rows);
    });
}
