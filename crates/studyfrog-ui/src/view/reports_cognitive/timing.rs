//! The timing charts of the cognitive profile: the distribution of answer times, and the scatter of
//! answer time against the length of the words.
use eframe::egui;
use studyfrog_service::cognitive_report::CognitiveProfile;

use super::BIN_S;
use crate::model::ui_language::LangState;
use crate::view::reports::i18n::text;
use crate::view::reports_cognitive_charts::{bars, latency_scatter};
use crate::view::{home_hero, kit};

/// The distribution of answer times, as bars in bins of `BIN_S` seconds.
pub(super) fn answer_times(ui: &mut egui::Ui, lang: &LangState, p: &CognitiveProfile) {
    kit::section(ui, &text(lang, "reports-cog-times-heading"));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if p.latency_bins.iter().all(|c| *c == 0) {
            ui.label(text(lang, "reports-cog-times-empty"));
        } else {
            bars(ui, &p.latency_bins, BIN_S);
        }
    });
}

/// The answer time against the length of the words, one point per timed answer.
pub(super) fn length_scatter(ui: &mut egui::Ui, lang: &LangState, p: &CognitiveProfile) {
    kit::section(ui, &text(lang, "reports-cog-scatter-heading"));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if p.length_points.is_empty() {
            ui.label(text(lang, "reports-cog-times-empty"));
        } else {
            latency_scatter(ui, &p.length_points);
        }
    });
}
