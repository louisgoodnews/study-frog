//! The reviews-ahead section of the memory tab: the forecast per day, its weekly totals, and the
//! line that says how well the forecast matched a backtest.
use eframe::egui;
use studyfrog_service::reports::{BacktestReport, ReportBundle};

use super::labels::day_label;
use crate::view::home_hero;
use crate::view::kit::{self, BarRow};

/// One sentence saying how the forecast was checked against history, and how far off it was.
fn backtest_line(b: &BacktestReport) -> String {
    let Some(e) = &b.error else {
        return "The forecast could not be checked yet.".to_owned();
    };
    let side = if e.bias >= 0.0 { "high" } else { "low" };
    let basis = if b.simulated {
        "a simulated history (yours is too short)"
    } else {
        "your own history"
    };
    format!(
        "Checked on {basis}: weekly totals were off by {:.0} %, and the forecast ran {:.0} % {side} overall.",
        e.weekly_error * 100.0,
        e.bias.abs() * 100.0
    )
}

/// The reviews-ahead section: the total, the first week as bars, the later weeks as totals, and the
/// backtest line.
pub(super) fn forecast(r: &ReportBundle, ui: &mut egui::Ui) {
    ui.add_space(8.0);
    kit::section(ui, "Reviews ahead");
    let total: f32 = r.forecast.iter().sum();
    ui.label(format!(
        "About {total:.0} reviews in the next {} days.",
        r.forecast.len()
    ));
    let most = r.forecast.iter().copied().fold(1.0_f32, f32::max);
    let rows: Vec<_> = r
        .forecast
        .iter()
        .take(7)
        .enumerate()
        .map(|(i, n)| BarRow {
            label: day_label(i),
            fraction: n / most,
            text: format!("{n:.0}"),
            color: None,
        })
        .collect();
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        kit::bar_rows(ui, "reports-forecast", &rows);
    });
    for (week, chunk) in r.forecast.chunks(7).enumerate().skip(1) {
        let week_total: f32 = chunk.iter().sum();
        ui.label(format!(
            "Days {}-{}: about {week_total:.0}",
            week * 7,
            week * 7 + chunk.len() - 1
        ));
    }
    kit::reading(ui, |ui| ui.weak(backtest_line(&r.backtest)));
}
