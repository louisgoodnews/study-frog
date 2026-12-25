//! The Cognitive profile tab (STORY-0178, BUG-0030): the learning velocity curve, the answer-time
//! distribution, the semantic accuracy trend, the metacognitive calibration and the timing, recall
//! and consolidation charts, the estimated difficulty of each item and the adaptive schedule against the
//! fixed one (EPIC-060, STORY-0177). Read-only; the numbers come from the review history and the telemetry.

mod curves;
mod sections;
mod timing;

use eframe::egui;
use studyfrog_service::cognitive_report::Calibration;

use crate::model::ui_language::LangState;
use crate::msg::Msg;
use crate::state::State;
use crate::view::reports::i18n::{text, text_args};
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
    let lang = &state.lang;
    let Some(reports) = &state.reports else {
        ui.label(text(lang, "reports-computing"));
        return;
    };
    let p = &reports.cognitive;
    egui::ScrollArea::vertical().show(ui, |ui| {
        crate::view::kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {
            let (answers, timed) = (p.answers.to_string(), p.timed.to_string());
            ui.label(text_args(
                lang,
                "reports-cog-summary",
                &[("answers", &answers), ("timed", &timed)],
            ));
            calibration(ui, lang, p.calibration);
            velocity(ui, lang, p);
            answer_times(ui, lang, p);
            semantic(ui, lang, p);
            length_scatter(ui, lang, p);
            weekly_pass(ui, lang, p);
            consolidation(ui, lang, p);
            difficulty_list(ui, lang, &p.item_difficulty);
            schedule(ui, lang, p.schedule);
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
fn calibration(ui: &mut egui::Ui, lang: &LangState, c: Option<Calibration>) {
    kit::section(ui, &text(lang, "reports-cal-heading"));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let Some(c) = c else {
            ui.label(text(lang, "reports-cog-cal-empty"));
            return;
        };
        bar(ui, &text(lang, "reports-cog-rated-easy"), c.easy_share);
        bar(ui, &text(lang, "reports-cog-in-time"), c.in_time_share);
        let gap = c.easy_share - c.in_time_share;
        let key = if gap > GAP {
            "reports-cog-cal-generous"
        } else if gap < -GAP {
            "reports-cog-cal-underrate"
        } else {
            "reports-cog-cal-agree"
        };
        ui.label(text(lang, key));
    });
}
