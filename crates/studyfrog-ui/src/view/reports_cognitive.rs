//! The Cognitive profile tab (STORY-0178, BUG-0030): the learning velocity curve, the answer-time
//! distribution, the semantic accuracy trend, the metacognitive calibration and the timing, recall
//! and consolidation charts, the estimated difficulty of each item and the adaptive schedule against the
//! fixed one (EPIC-060, STORY-0177). Read-only; the numbers come from the review history and the telemetry.

mod sections;

use eframe::egui;
use studyfrog_service::cognitive_report::{Calibration, CognitiveProfile};

use crate::msg::Msg;
use crate::state::State;
use crate::view::reports_cognitive_charts::{bars, curve, latency_scatter};
use crate::view::{home_hero, kit, redesign_parts};

pub use sections::{difficulty_list, schedule};

/// The gap, in shares, beyond which the calibration note names a mismatch.
const GAP: f32 = 0.15;
/// Width of one answer-time bin, in seconds, as the chart labels it.
const BIN_S: u32 = 2;

/// Draw the cognitive profile tab.
pub fn draw(state: &State, ui: &mut egui::Ui, _out: &mut Vec<Msg>) {
    let Some(reports) = &state.reports else {
        ui.label("Computing the reports…");
        return;
    };
    let p = &reports.cognitive;
    egui::ScrollArea::vertical().show(ui, |ui| {
        crate::view::kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {
            ui.label(format!(
                "{} reviews in the history, {} with answer timing.",
                p.answers, p.timed
            ));
            calibration(ui, p.calibration);
            velocity(ui, p);
            answer_times(ui, p);
            semantic(ui, p);
            length_scatter(ui, p);
            weekly_pass(ui, p);
            consolidation(ui, p);
            difficulty_list(ui, &p.item_difficulty);
            schedule(ui, p.schedule);
        });
    });
}

fn bar(ui: &mut egui::Ui, label: &str, share: f32) {
    ui.horizontal(|ui| {
        ui.label(label);
        redesign_parts::progress_sized(ui, 200.0, 20.0, share, &format!("{:.0}%", share * 100.0));
    });
}

/// Ratings against timing, and what the gap between them says.
fn calibration(ui: &mut egui::Ui, c: Option<Calibration>) {
    kit::section(ui, "Metacognitive calibration");
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let Some(c) = c else {
            ui.label("Answer times are needed to compare your ratings with your timing.");
            return;
        };
        bar(ui, "Rated Easy", c.easy_share);
        bar(ui, "Answered in time", c.in_time_share);
        let gap = c.easy_share - c.in_time_share;
        let note = if gap > GAP {
            "You rate answers Easy more often than you answer them in time. The ratings may be generous."
        } else if gap < -GAP {
            "You answer in time more often than you rate them Easy. You may be under-rating your recall."
        } else {
            "Your ratings and your timing agree closely."
        };
        ui.label(note);
    });
}

/// The label under the last point of a curve: the unit and the last x, for example `week 3`.
fn end_label(points: &[(f32, f32)], unit: &str) -> String {
    let last = points.last().map_or(0.0, |(x, _)| *x);
    format!("{unit} {last:.0}")
}

/// Learning velocity: the figure, and the curve of passing answers per minute of answering, by
/// cumulative answering minutes.
fn velocity(ui: &mut egui::Ui, p: &CognitiveProfile) {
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

/// The distribution of answer times.
fn answer_times(ui: &mut egui::Ui, p: &CognitiveProfile) {
    kit::section(ui, "Answer times, in bins of 2 seconds");
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if p.latency_bins.iter().all(|c| *c == 0) {
            ui.label("No timed answers yet.");
        } else {
            bars(ui, &p.latency_bins, BIN_S);
        }
    });
}

/// The semantic accuracy trend: the running mean of the judged answers' scores, or why there is none.
fn semantic(ui: &mut egui::Ui, p: &CognitiveProfile) {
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

fn length_scatter(ui: &mut egui::Ui, p: &CognitiveProfile) {
    kit::section(ui, "Answer time against the length of the words");
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if p.length_points.is_empty() {
            ui.label("No timed answers yet.");
        } else {
            latency_scatter(ui, &p.length_points);
        }
    });
}

fn weekly_pass(ui: &mut egui::Ui, p: &CognitiveProfile) {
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
fn consolidation(ui: &mut egui::Ui, p: &CognitiveProfile) {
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
