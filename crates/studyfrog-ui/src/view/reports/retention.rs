//! The retention report of the memory tab: how often an item was recalled, by the time since its
//! previous review, as one bar per interval.
use std::cell::RefCell;

use eframe::egui;
use studyfrog_report::retention::{RetentionBucket, retention_rate};
use studyfrog_service::reports::ReportBundle;

use super::i18n::{fmt_buf, lang_id, text, text_args, text_count};
use crate::model::ui_language::LangState;
use crate::view::home_hero;
use crate::view::kit::{self, BarRow};

/// The label of a retention interval: a single day, a range, or an open range such as `30+ days`.
pub(super) fn bucket_label(lang: &LangState, b: &RetentionBucket) -> String {
    let (mut b0, mut b1) = ([0_u8; 24], [0_u8; 24]);
    match (b.from_days, b.to_days) {
        (f, t) if f == t => text_count(lang, "reports-retention-day", "n", f as usize, &[]),
        (f, u32::MAX) => {
            let from = fmt_buf(&mut b0, format_args!("{f}"));
            text_args(lang, "reports-retention-days-plus", &[("from", from)])
        }
        (f, t) => {
            let from = fmt_buf(&mut b0, format_args!("{f}"));
            let to = fmt_buf(&mut b1, format_args!("{t}"));
            text_args(
                lang,
                "reports-retention-days-range",
                &[("from", from), ("to", to)],
            )
        }
    }
}

/// Builds the retention bars for non-empty intervals.
fn build_rows(r: &ReportBundle, lang: &LangState) -> Vec<BarRow> {
    r.retention
        .iter()
        .filter(|b| b.reviews > 0)
        .map(|b| {
            let rate = retention_rate(b).unwrap_or(0.0);
            let (mut b0, mut b1) = ([0_u8; 24], [0_u8; 24]);
            let percent = fmt_buf(&mut b0, format_args!("{:.0}", rate * 100.0));
            let reviews = fmt_buf(&mut b1, format_args!("{}", b.reviews));
            BarRow {
                label: bucket_label(lang, b),
                fraction: rate,
                text: text_args(
                    lang,
                    "reports-retention-bar-text",
                    &[("percent", percent), ("reviews", reviews)],
                ),
                color: None,
            }
        })
        .collect()
}

/// Cached `(catalogue, buckets, formatted rows)` snapshot for the retention section.
type RetentionCache = (usize, Vec<RetentionBucket>, Vec<BarRow>);

/// The retention section: its heading, a note on what it measures, and the bars of the intervals
/// that have reviews.
pub(super) fn retention(r: &ReportBundle, lang: &LangState, ui: &mut egui::Ui) {
    ui.add_space(8.0);
    kit::section(ui, &text(lang, "reports-retention-heading"));
    kit::reading(ui, |ui| ui.weak(text(lang, "reports-retention-desc")));
    thread_local! {
        static CACHE: RefCell<Option<RetentionCache>> = const { RefCell::new(None) };
    }
    let id = lang_id(lang);
    CACHE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let hit = slot
            .as_ref()
            .is_some_and(|(c, b, _)| *c == id && *b == r.retention);
        if !hit {
            *slot = None;
        }
        let rows = &slot
            .get_or_insert_with(|| (id, r.retention.clone(), build_rows(r, lang)))
            .2;
        home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            kit::bar_rows(ui, "reports-retention", rows);
        });
    });
}
