//! The time-to-answer section of the memory tab: the summary line, the histogram of answer times,
//! and the summary for each difficulty mark.
use std::borrow::Cow;
use std::cell::RefCell;

use eframe::egui;
use studyfrog_core::event::difficulty_name;
use studyfrog_report::latency::LatencyStats;
use studyfrog_service::reports::{MarkLatency, ReportBundle};

use super::i18n::{fmt_buf, lang_id, text, text_args};
use super::labels::bin_label;
use crate::model::ui_language::LangState;
use crate::view::home_hero;
use crate::view::kit::{self, BarRow};

/// Milliseconds as seconds with one decimal place, for example `2.5 s`.
pub(super) fn seconds(lang: &LangState, ms: u32) -> String {
    let mut buf = [0_u8; 24];
    let val = fmt_buf(&mut buf, format_args!("{:.1}", f64::from(ms) / 1000.0));
    text_args(lang, "reports-unit-sec", &[("value", val)])
}

/// The one-line summary of a set of answer times: median, 90 and 95 percent, and the count.
fn stats_line(s: &LatencyStats, lang: &LangState) -> String {
    let mut buf = [0_u8; 24];
    let (p50, p90, p95, n) = (
        seconds(lang, s.p50),
        seconds(lang, s.p90),
        seconds(lang, s.p95),
        fmt_buf(&mut buf, format_args!("{}", s.n)),
    );
    text_args(
        lang,
        "reports-latency-stats",
        &[("p50", &p50), ("p90", &p90), ("p95", &p95), ("n", n)],
    )
}

/// Cached formatted output of the latency section for one `(catalogue, stats, histogram, by_mark)` snapshot.
struct CachedLatency {
    cat: usize,
    stats: LatencyStats,
    hist: Vec<u32>,
    marks: Vec<MarkLatency>,
    summary: String,
    rows: Vec<BarRow>,
    mark_lines: Vec<String>,
}

/// Builds the cached summary line, histogram bars and per-mark lines for `stats`.
fn build_cached(
    cat: usize,
    stats: LatencyStats,
    r: &ReportBundle,
    lang: &LangState,
) -> CachedLatency {
    let most = r.histogram.iter().copied().max().unwrap_or(1).max(1);
    let rows = r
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
    let mark_lines = r
        .by_mark
        .iter()
        .map(|m| {
            let name: Cow<'_, str> = match m.mark {
                Some(d) => Cow::Borrowed(difficulty_name(d)),
                None => text(lang, "reports-latency-not-marked"),
            };
            let stats_str = stats_line(&m.stats, lang);
            text_args(
                lang,
                "reports-latency-marked",
                &[("mark", name.as_ref()), ("stats", &stats_str)],
            )
        })
        .collect();
    CachedLatency {
        cat,
        stats,
        hist: r.histogram.clone(),
        marks: r.by_mark.clone(),
        summary: stats_line(&stats, lang),
        rows,
        mark_lines,
    }
}

/// The time-to-answer section: the summary, the histogram bars and one line per difficulty mark.
pub(super) fn latency(r: &ReportBundle, lang: &LangState, ui: &mut egui::Ui) {
    ui.add_space(8.0);
    kit::section(ui, &text(lang, "reports-latency-heading"));
    let Some(stats) = r.latency else {
        ui.label(text(lang, "reports-latency-empty"));
        return;
    };
    thread_local! {
        static CACHE: RefCell<Option<CachedLatency>> = const { RefCell::new(None) };
    }
    let id = lang_id(lang);
    CACHE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let hit = slot.as_ref().is_some_and(|c| {
            c.cat == id && c.stats == stats && c.hist == r.histogram && c.marks == r.by_mark
        });
        if !hit {
            *slot = None;
        }
        let c = slot.get_or_insert_with(|| build_cached(id, stats, r, lang));
        kit::reading(ui, |ui| ui.label(&c.summary));
        home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            kit::bar_rows(ui, "reports-latency", &c.rows);
        });
        for line in &c.mark_lines {
            kit::reading(ui, |ui| ui.label(line));
        }
    });
}
