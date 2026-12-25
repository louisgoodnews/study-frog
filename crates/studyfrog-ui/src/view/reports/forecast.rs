//! The reviews-ahead section of the memory tab: the forecast per day, its weekly totals, and the
//! line that says how well the forecast matched a backtest.
use std::cell::RefCell;

use eframe::egui;
use studyfrog_service::reports::{BacktestReport, ReportBundle};

use super::i18n::{fmt_buf, lang_id, text, text_args};
use super::labels::day_label;
use crate::model::ui_language::LangState;
use crate::view::home_hero;
use crate::view::kit::{self, BarRow};

/// One sentence saying how the forecast was checked against history, and how far off it was.
fn backtest_line(b: &BacktestReport, lang: &LangState) -> String {
    let Some(e) = &b.error else {
        return text(lang, "reports-forecast-no-check").into_owned();
    };
    let side = text(
        lang,
        if e.bias >= 0.0 {
            "reports-forecast-high"
        } else {
            "reports-forecast-low"
        },
    );
    let basis = text(
        lang,
        if b.simulated {
            "reports-forecast-basis-sim"
        } else {
            "reports-forecast-basis-own"
        },
    );
    let (mut b0, mut b1) = ([0_u8; 24], [0_u8; 24]);
    let weekly = fmt_buf(&mut b0, format_args!("{:.0}", e.weekly_error * 100.0));
    let bias = fmt_buf(&mut b1, format_args!("{:.0}", e.bias.abs() * 100.0));
    text_args(
        lang,
        "reports-forecast-backtest",
        &[
            ("basis", &basis),
            ("weekly", weekly),
            ("bias", bias),
            ("side", &side),
        ],
    )
}

/// Cached formatted strings and bars for one `(catalogue, forecast, backtest)` snapshot.
struct CachedForecast {
    cat: usize,
    forecast: Vec<f32>,
    backtest: BacktestReport,
    summary: String,
    rows: Vec<BarRow>,
    weeks: Vec<String>,
    backtest_text: String,
}

/// Builds the cached summary, first-week bars, later-week lines and backtest text.
fn build_cached(cat: usize, r: &ReportBundle, lang: &LangState) -> CachedForecast {
    let (mut b0, mut b1, mut b2) = ([0_u8; 24], [0_u8; 24], [0_u8; 24]);
    let total = fmt_buf(
        &mut b0,
        format_args!("{:.0}", r.forecast.iter().sum::<f32>()),
    );
    let days = fmt_buf(&mut b1, format_args!("{}", r.forecast.len()));
    let summary = text_args(
        lang,
        "reports-forecast-summary",
        &[("total", total), ("days", days)],
    );
    let most = r.forecast.iter().copied().fold(1.0_f32, f32::max);
    let rows = r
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
    let weeks = r
        .forecast
        .chunks(7)
        .enumerate()
        .skip(1)
        .map(|(week, chunk)| {
            let wt = fmt_buf(&mut b0, format_args!("{:.0}", chunk.iter().sum::<f32>()));
            let from = fmt_buf(&mut b1, format_args!("{}", week * 7));
            let to = fmt_buf(&mut b2, format_args!("{}", week * 7 + chunk.len() - 1));
            text_args(
                lang,
                "reports-forecast-week-total",
                &[("from", from), ("to", to), ("total", wt)],
            )
        })
        .collect();
    CachedForecast {
        cat,
        forecast: r.forecast.clone(),
        backtest: r.backtest,
        summary,
        rows,
        weeks,
        backtest_text: backtest_line(&r.backtest, lang),
    }
}

/// The reviews-ahead section: the total, the first week as bars, the later weeks as totals, and the
/// backtest line.
pub(super) fn forecast(r: &ReportBundle, lang: &LangState, ui: &mut egui::Ui) {
    ui.add_space(8.0);
    kit::section(ui, &text(lang, "reports-forecast-heading"));
    thread_local! {
        static CACHE: RefCell<Option<CachedForecast>> = const { RefCell::new(None) };
    }
    let id = lang_id(lang);
    CACHE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let hit = slot
            .as_ref()
            .is_some_and(|c| c.cat == id && c.forecast == r.forecast && c.backtest == r.backtest);
        if !hit {
            *slot = None;
        }
        let c = slot.get_or_insert_with(|| build_cached(id, r, lang));
        ui.label(&c.summary);
        home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            kit::bar_rows(ui, "reports-forecast", &c.rows);
        });
        for line in &c.weeks {
            ui.label(line);
        }
        kit::reading(ui, |ui| ui.weak(&c.backtest_text));
    });
}
