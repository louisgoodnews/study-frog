//! The performance-over-time part of the calibration report: one card per day with its bars for
//! self-rating, accuracy and familiarity, and the gap between rating and accuracy.
use eframe::egui;
use studyfrog_core::civil::format_date;
use studyfrog_report::calibration::{CalibrationBucket, CalibrationReport};

use crate::model::ui_language::LangState;
use crate::view::reports::i18n::{text, text_args};

/// One labelled bar of a day, with its value as text on the bar.
fn bar(ui: &mut egui::Ui, label: &str, fraction: f32, text: String) {
    ui.horizontal(|ui| {
        ui.label(label);
        crate::view::redesign_parts::progress_sized(ui, 160.0, 18.0, fraction, &text);
    });
}

/// The timeline section: its heading, a note, and one card per day, newest first.
pub(super) fn over_time(cal: &CalibrationReport, lang: &LangState, ui: &mut egui::Ui) {
    crate::view::kit::section(ui, &text(lang, "reports-cal-timeline-heading"));
    crate::view::kit::reading(ui, |ui| ui.weak(text(lang, "reports-cal-timeline-desc")));

    if cal.buckets.is_empty() {
        ui.label(text(lang, "reports-cal-timeline-empty"));
        return;
    }

    ui.add_space(6.0);
    for b in cal.buckets.iter().rev() {
        crate::view::home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            bucket_row(ui, lang, b);
        });
        ui.add_space(6.0);
    }
}

/// One day's card content: the date and counts, the three bars, and the gap in words.
fn bucket_row(ui: &mut egui::Ui, lang: &LangState, b: &CalibrationBucket) {
    let date_str = format_date(b.date);
    ui.horizontal(|ui| {
        ui.strong(format!("{date_str}:"));
        let (reviews, entries) = (b.reviews.to_string(), b.entries.to_string());
        ui.weak(text_args(
            lang,
            "reports-cal-day-counts",
            &[("reviews", &reviews), ("entries", &entries)],
        ));
    });

    ui.horizontal_wrapped(|ui| {
        if let Some(s) = b.self_score {
            let lbl = format!("{} ", text(lang, "reports-cal-bar-self"));
            bar(ui, &lbl, s, format!("{:.0} %", s * 100.0));
        } else {
            ui.label(text(lang, "reports-cal-bar-self-none"));
        }

        if let Some(a) = b.accuracy {
            let lbl = format!("{} ", text(lang, "reports-cal-bar-accuracy"));
            bar(ui, &lbl, a, format!("{:.0} %", a * 100.0));
        } else {
            ui.label(text(lang, "reports-cal-bar-accuracy-none"));
        }

        if let Some(f) = b.familiarity {
            let lbl = format!("{} ", text(lang, "reports-cal-bar-familiarity"));
            bar(ui, &lbl, f, format!("{:.0} %", f * 100.0));
        }
    });

    if let Some(g) = b.gap {
        let side_key = if g > 0.05 {
            "reports-cal-overconfident"
        } else if g < -0.05 {
            "reports-cal-underconfident"
        } else {
            "reports-cal-well-calibrated"
        };
        let gap = format!("{:+0.1}", g * 100.0);
        let side = text(lang, side_key);
        ui.weak(text_args(
            lang,
            "reports-cal-day-gap",
            &[("gap", &gap), ("side", &side)],
        ));
    }
}
