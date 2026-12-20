//! The hint section of the memory reports (STORY-0326): how often a hint was opened, recall with and without one,
//! the hint use of each stack in recent weeks, the items that most often needed one, and how long a hint took to open.
//! Every line is translated through the catalogue.

use eframe::egui;
use studyfrog_report::retention::{RetentionBucket, retention_rate};
use studyfrog_service::reports::{HintReport, ReportBundle};

use super::latency::seconds;
use super::retention::bucket_label;
use crate::model::ui_language::{LangState, label, label_args};
use crate::view::home_hero;
use crate::view::kit::{self, BarRow};

/// A rate as a whole percentage, for example `42 %`.
fn percent(rate: f32) -> String {
    format!("{:.0} %", rate * 100.0)
}

/// One bar for the reviews of one side of an interval, or nothing when that side has no reviews.
fn side_row(lang: &LangState, name: String, key: &str, b: &RetentionBucket) -> Option<BarRow> {
    if b.reviews == 0 {
        return None;
    }
    let rate = retention_rate(b).unwrap_or(0.0);
    let (shown, n) = (percent(rate), b.reviews.to_string());
    Some(BarRow {
        label: name,
        fraction: rate,
        text: label_args(lang, key, &[("rate", shown.as_str()), ("n", n.as_str())]),
        color: None,
    })
}

/// The hint section of the memory tab: a summary, then the recall, the weekly use and the timing. The most hinted
/// items are on the familiarity tab (`most`).
pub(super) fn hints(r: &ReportBundle, lang: &LangState, ui: &mut egui::Ui) {
    let h = &r.hints;
    ui.add_space(8.0);
    kit::section(ui, &label(lang, "reports-hints-title").into_owned());
    if h.hinted == 0 {
        kit::reading(ui, |ui| ui.label(label(lang, "reports-hints-none").into_owned()));
    } else {
        let (hinted, reviews) = (h.hinted.to_string(), r.reviews.to_string());
        let text = label_args(
            lang,
            "reports-hints-summary",
            &[("hinted", hinted.as_str()), ("reviews", reviews.as_str())],
        );
        kit::reading(ui, |ui| ui.label(text));
    }
    retention_rows(h, lang, ui);
    weekly(h, lang, ui);
    opened(r, lang, ui);
}

/// Recall per interval, one bar for the reviews without a hint and one for those with it.
fn retention_rows(h: &HintReport, lang: &LangState, ui: &mut egui::Ui) {
    let rows: Vec<BarRow> = h
        .retention
        .iter()
        .flat_map(|b| {
            [
                side_row(lang, bucket_label(&b.plain), "reports-hints-plain", &b.plain),
                side_row(lang, bucket_label(&b.hinted), "reports-hints-hinted", &b.hinted),
            ]
        })
        .flatten()
        .collect();
    if rows.is_empty() {
        return;
    }
    kit::reading(ui, |ui| ui.label(label(lang, "reports-hints-retention").into_owned()));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        kit::bar_rows(ui, "reports-hints-retention", &rows);
    });
}

/// The hint use of each stack in its recent weeks, one line per stack and week.
fn weekly(h: &HintReport, lang: &LangState, ui: &mut egui::Ui) {
    if h.weekly.is_empty() {
        return;
    }
    kit::reading(ui, |ui| ui.label(label(lang, "reports-hints-weekly").into_owned()));
    for w in &h.weekly {
        let (weeks, hinted, reviews) = (
            w.weeks_ago.to_string(),
            w.hinted.to_string(),
            w.reviews.to_string(),
        );
        let text = label_args(
            lang,
            "reports-hints-week",
            &[
                ("stack", w.stack.as_str()),
                ("weeks", weeks.as_str()),
                ("hinted", hinted.as_str()),
                ("reviews", reviews.as_str()),
            ],
        );
        kit::reading(ui, |ui| ui.label(text));
    }
}

/// The items that most often needed a hint, with their familiarity when they have a history.
pub(crate) fn most(h: &HintReport, lang: &LangState, ui: &mut egui::Ui) {
    if h.most_hinted.is_empty() {
        return;
    }
    kit::reading(ui, |ui| ui.label(label(lang, "reports-hints-most").into_owned()));
    for it in &h.most_hinted {
        let (hinted, reviews) = (it.hinted.to_string(), it.reviews.to_string());
        let (key, shown) = match it.percent {
            Some(p) => ("reports-hints-item", format!("{p} %")),
            None => ("reports-hints-item-new", String::new()),
        };
        let text = label_args(
            lang,
            key,
            &[
                ("title", it.title.as_str()),
                ("hinted", hinted.as_str()),
                ("reviews", reviews.as_str()),
                ("percent", shown.as_str()),
            ],
        );
        kit::reading(ui, |ui| ui.label(text));
    }
}

/// The median answer time beside the median time until a hint was opened.
fn opened(r: &ReportBundle, lang: &LangState, ui: &mut egui::Ui) {
    let Some(hint) = &r.hints.opened_after else {
        kit::reading(ui, |ui| ui.label(label(lang, "reports-hints-opened-none").into_owned()));
        return;
    };
    let answer = r.latency.map_or("-".to_owned(), |s| seconds(s.p50));
    let (hint_s, n) = (seconds(hint.p50), hint.n.to_string());
    let text = label_args(
        lang,
        "reports-hints-opened",
        &[
            ("answer", answer.as_str()),
            ("hint", hint_s.as_str()),
            ("n", n.as_str()),
        ],
    );
    kit::reading(ui, |ui| ui.label(text));
}
