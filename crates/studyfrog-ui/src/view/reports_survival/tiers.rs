//! Stability-tier curves of the survival report.

use eframe::egui;
use studyfrog_report::retention_survival::{TierCurve, predicted_of, rate_of};

use super::percent;
use crate::model::ui_language::LangState;
use crate::view::kit::{self, BarRow};
use crate::view::reports::i18n::{fmt_buf, text_args};

/// Returns the label of a time-to-stability ratio band, open-ended when its upper bound is infinite.
fn ratio_label(from: f32, to: f32, lang: &LangState) -> String {
    let (mut b0, mut b1) = ([0_u8; 24], [0_u8; 24]);
    let from_s = fmt_buf(&mut b0, format_args!("{from}"));
    if to.is_infinite() {
        text_args(lang, "reports-survival-ratio-plus", &[("from", from_s)])
    } else {
        let to_s = fmt_buf(&mut b1, format_args!("{to}"));
        text_args(
            lang,
            "reports-survival-ratio-range",
            &[("from", from_s), ("to", to_s)],
        )
    }
}

/// Returns the label of a stability tier in days, open-ended when its upper bound is infinite.
fn tier_label(t: &TierCurve, lang: &LangState) -> String {
    let (mut b0, mut b1) = ([0_u8; 24], [0_u8; 24]);
    let from_s = fmt_buf(&mut b0, format_args!("{}", t.from_days));
    if t.to_days.is_infinite() {
        text_args(lang, "reports-survival-tier-plus", &[("from", from_s)])
    } else {
        let to_s = fmt_buf(&mut b1, format_args!("{}", t.to_days));
        text_args(
            lang,
            "reports-survival-tier-range",
            &[("from", from_s), ("to", to_s)],
        )
    }
}

/// Draws one stability tier with its number of reviews, its fit error and a bar for each ratio band with reviews.
pub(super) fn tier(t: &TierCurve, i: usize, lang: &LangState, ui: &mut egui::Ui) {
    let tier_name = tier_label(t, lang);
    let reviews = t.total.reviews.to_string();
    let header = match t.rmse {
        Some(e) => {
            let rmse = format!("{:.0}", e * 100.0);
            text_args(
                lang,
                "reports-survival-tier-header-rmse",
                &[("tier", &tier_name), ("reviews", &reviews), ("rmse", &rmse)],
            )
        }
        None => text_args(
            lang,
            "reports-survival-tier-header",
            &[("tier", &tier_name), ("reviews", &reviews)],
        ),
    };
    ui.label(header);
    let rows: Vec<BarRow> = t
        .bins
        .iter()
        .filter(|b| b.count.reviews > 0)
        .map(|b| {
            let measured = percent(rate_of(&b.count), lang);
            let predicted = percent(predicted_of(&b.count), lang);
            let count = b.count.reviews.to_string();
            BarRow {
                label: ratio_label(b.from_ratio, b.to_ratio, lang),
                fraction: rate_of(&b.count).unwrap_or(0.0),
                text: text_args(
                    lang,
                    "reports-survival-bar",
                    &[
                        ("measured", &measured),
                        ("predicted", &predicted),
                        ("reviews", &count),
                    ],
                ),
                color: None,
            }
        })
        .collect();
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        kit::bar_rows(ui, &format!("reports-tier-{i}"), &rows);
    });
}
