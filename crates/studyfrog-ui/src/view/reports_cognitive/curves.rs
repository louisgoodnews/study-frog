//! The curve charts of the cognitive profile: learning velocity, semantic accuracy, the weekly
//! pass share and the consolidation gaps, each over time.
use eframe::egui;
use studyfrog_service::cognitive_report::CognitiveProfile;

use crate::model::ui_language::LangState;
use crate::view::reports::i18n::{text, text_args};
use crate::view::reports_cognitive_charts::curve;
use crate::view::{home_hero, kit};

/// The label under the last point of a curve: the unit and the last x, for example `week 3`.
fn end_label(points: &[(f32, f32)], unit: &str, lang: &LangState) -> String {
    let last = format!("{:.0}", points.last().map_or(0.0, |(x, _)| *x));
    text_args(
        lang,
        "reports-cog-end-label",
        &[("unit", unit), ("x", &last)],
    )
}

/// Learning velocity: the figure, and the curve of passing answers per minute of answering, by
/// cumulative answering minutes.
pub(super) fn velocity(ui: &mut egui::Ui, lang: &LangState, p: &CognitiveProfile) {
    kit::section(ui, &text(lang, "reports-cog-velocity-heading"));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        match p.velocity {
            Some(v) => {
                let val = format!("{v:.2}");
                ui.label(text_args(
                    lang,
                    "reports-cog-velocity-value",
                    &[("v", &val)],
                ))
            }
            None => ui.label(text(lang, "reports-cog-velocity-empty")),
        };
        if p.velocity_curve.is_empty() {
            return;
        }
        let top = p
            .velocity_curve
            .iter()
            .fold(f32::EPSILON, |m, (_, y)| m.max(*y));
        let minutes = format!("{:.1}", p.velocity_curve.last().map_or(0.0, |(x, _)| *x));
        let top_s = format!("{top:.2}");
        curve(
            ui,
            &p.velocity_curve,
            top,
            &text_args(lang, "reports-cog-per-min", &[("top", &top_s)]),
            &text_args(lang, "reports-cog-min-answering", &[("minutes", &minutes)]),
        );
    });
}

/// The semantic accuracy trend: the running mean of the judged answers' scores, or why there is none.
pub(super) fn semantic(ui: &mut egui::Ui, lang: &LangState, p: &CognitiveProfile) {
    kit::section(ui, &text(lang, "reports-cog-semantic-heading"));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if p.semantic_trend.is_empty() {
            ui.label(text(lang, "reports-cog-semantic-empty"));
            return;
        }
        let count = p.scored.to_string();
        ui.label(text_args(
            lang,
            "reports-cog-semantic-count",
            &[("count", &count)],
        ));
        let n = format!("{:.0}", p.semantic_trend.last().map_or(0.0, |(x, _)| *x));
        curve(
            ui,
            &p.semantic_trend,
            1.0,
            "100%",
            &text_args(lang, "reports-cog-answer-x", &[("n", &n)]),
        );
    });
}

/// The share of answers that passed, cumulative by week, as a curve.
pub(super) fn weekly_pass(ui: &mut egui::Ui, lang: &LangState, p: &CognitiveProfile) {
    kit::section(ui, &text(lang, "reports-cog-weekly-pass-heading"));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if p.weekly_pass.is_empty() {
            ui.label(text(lang, "reports-no-reviews"));
        } else {
            let unit = text(lang, "reports-cog-unit-week");
            curve(
                ui,
                &p.weekly_pass,
                1.0,
                "100%",
                &end_label(&p.weekly_pass, &unit, lang),
            );
        }
    });
}

/// The mean days between passing reviews, by week.
pub(super) fn consolidation(ui: &mut egui::Ui, lang: &LangState, p: &CognitiveProfile) {
    kit::section(ui, &text(lang, "reports-cog-consolidation-heading"));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if p.consolidation.is_empty() {
            ui.label(text(lang, "reports-cog-consolidation-empty"));
            return;
        }
        let top = p.consolidation.iter().fold(1.0_f32, |m, (_, d)| m.max(*d));
        let top_s = format!("{top:.0}");
        let unit = text(lang, "reports-cog-unit-week");
        curve(
            ui,
            &p.consolidation,
            top,
            &text_args(lang, "reports-cog-days-top", &[("top", &top_s)]),
            &end_label(&p.consolidation, &unit, lang),
        );
    });
}
