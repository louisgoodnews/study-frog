//! The curve charts of the cognitive profile: learning velocity, semantic accuracy, the weekly
//! pass share and the consolidation gaps, each over time.
use eframe::egui;
use studyfrog_service::cognitive_report::CognitiveProfile;

use crate::view::reports_cognitive_charts::curve;
use crate::view::{home_hero, kit};

/// The label under the last point of a curve: the unit and the last x, for example `week 3`.
fn end_label(points: &[(f32, f32)], unit: &str) -> String {
    let last = points.last().map_or(0.0, |(x, _)| *x);
    format!("{unit} {last:.0}")
}

/// Learning velocity: the figure, and the curve of passing answers per minute of answering, by
/// cumulative answering minutes.
pub(super) fn velocity(ui: &mut egui::Ui, p: &CognitiveProfile) {
    kit::section(ui, "Learning velocity");
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        match p.velocity {
            Some(v) => ui.label(format!("{v:.2} passing answers per minute of answering.")),
            None => ui.label("Needs more timed answers to measure."),
        };
        if p.velocity_curve.is_empty() {
            return;
        }
        let top = p
            .velocity_curve
            .iter()
            .fold(f32::EPSILON, |m, (_, y)| m.max(*y));
        let minutes = p.velocity_curve.last().map_or(0.0, |(x, _)| *x);
        curve(
            ui,
            &p.velocity_curve,
            top,
            &format!("{top:.2} per min"),
            &format!("{minutes:.1} min answering"),
        );
    });
}

/// The semantic accuracy trend: the running mean of the judged answers' scores, or why there is none.
pub(super) fn semantic(ui: &mut egui::Ui, p: &CognitiveProfile) {
    kit::section(ui, "Semantic accuracy over time");
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if p.semantic_trend.is_empty() {
            ui.label(
                "Not shown yet: no answer has a semantic score. A typed answer that is judged records one; flip-mode answers have nothing to score.",
            );
            return;
        }
        ui.label(format!("{} judged answers.", p.scored));
        let n = p.semantic_trend.last().map_or(0.0, |(x, _)| *x);
        curve(
            ui,
            &p.semantic_trend,
            1.0,
            "100%",
            &format!("answer {n:.0}"),
        );
    });
}

/// The share of answers that passed, cumulative by week, as a curve.
pub(super) fn weekly_pass(ui: &mut egui::Ui, p: &CognitiveProfile) {
    kit::section(ui, "Share of answers that passed, cumulative by week");
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if p.weekly_pass.is_empty() {
            ui.label("No reviews yet.");
        } else {
            curve(
                ui,
                &p.weekly_pass,
                1.0,
                "100%",
                &end_label(&p.weekly_pass, "week"),
            );
        }
    });
}

/// The mean days between passing reviews, by week.
pub(super) fn consolidation(ui: &mut egui::Ui, p: &CognitiveProfile) {
    kit::section(ui, "Days between passing reviews, by week (consolidation)");
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if p.consolidation.is_empty() {
            ui.label("No passing reviews with a gap yet.");
            return;
        }
        let top = p.consolidation.iter().fold(1.0_f32, |m, (_, d)| m.max(*d));
        curve(
            ui,
            &p.consolidation,
            top,
            &format!("{top:.0} days"),
            &end_label(&p.consolidation, "week"),
        );
    });
}
