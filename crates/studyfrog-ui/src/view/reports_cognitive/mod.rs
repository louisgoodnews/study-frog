//! The Cognitive profile tab (STORY-0178, BUG-0030): the learning velocity curve, the answer-time
//! distribution, the semantic accuracy trend, the metacognitive calibration and the timing, recall
//! and consolidation charts, the estimated difficulty of each item and the adaptive schedule against the
//! fixed one (EPIC-060, STORY-0177). Read-only; the numbers come from the review history and the telemetry.

mod curves;
mod sections;
mod timing;

use eframe::egui;
use studyfrog_service::cognitive_report::Calibration;

use crate::msg::Msg;
use crate::state::State;
use crate::view::{home_hero, kit, redesign_parts};

use curves::{consolidation, semantic, velocity, weekly_pass};
use timing::{answer_times, length_scatter};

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

/// One labelled share bar: the label, then a bar with its percentage.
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
