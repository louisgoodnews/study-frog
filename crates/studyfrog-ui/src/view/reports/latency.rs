//! The time-to-answer section of the memory tab: the summary line, the histogram of answer times,
//! and the summary for each difficulty mark.
use eframe::egui;
use studyfrog_core::event::{Difficulty, difficulty_name};
use studyfrog_report::latency::LatencyStats;
use studyfrog_service::reports::ReportBundle;

use super::labels::bin_label;
use crate::view::home_hero;
use crate::view::kit::{self, BarRow};

/// Milliseconds as seconds with one decimal place, for example `2.5 s`.
pub(super) fn seconds(ms: u32) -> String {
    format!("{:.1} s", f64::from(ms) / 1000.0)
}

/// The one-line summary of a set of answer times: median, 90 and 95 percent, and the count.
fn stats_line(s: &LatencyStats) -> String {
    format!(
        "median {}, 90 % under {}, 95 % under {} ({} answers)",
        seconds(s.p50),
        seconds(s.p90),
        seconds(s.p95),
        s.n
    )
}

/// The time-to-answer section: the summary, the histogram bars and one line per difficulty mark.
pub(super) fn latency(r: &ReportBundle, ui: &mut egui::Ui) {
    ui.add_space(8.0);
    kit::section(ui, "Time to answer");
    let Some(stats) = &r.latency else {
        ui.label("No answer times recorded yet.");
        return;
    };
    kit::reading(ui, |ui| ui.label(stats_line(stats)));
    let most = r.histogram.iter().copied().max().unwrap_or(1).max(1);
    let rows: Vec<_> = r
        .histogram
        .iter()
        .enumerate()
        .filter(|(_, n)| **n > 0)
        .map(|(i, n)| BarRow {
            label: bin_label(i),
            fraction: *n as f32 / most as f32,
            text: n.to_string(),
            color: None,
        })
        .collect();
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        kit::bar_rows(ui, "reports-latency", &rows);
    });
    for m in &r.by_mark {
        let name = m
            .mark
            .map_or("not marked", |d: Difficulty| difficulty_name(d));
        kit::reading(ui, |ui| {
            ui.label(format!("Marked {name}: {}", stats_line(&m.stats)))
        });
    }
}
