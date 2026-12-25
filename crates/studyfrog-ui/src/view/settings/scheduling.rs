//! The Scheduling group of the settings: the read-only scheduler values and the calibration choice.

use super::*;
use crate::model::ui_language::{label, label_args};

/// The scheduler settings the vault uses (read-only) and where to change them.
pub(super) fn scheduling(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let title = label(&state.lang, "ui-settings-sched-title");
    card_section(ui, &title, |ui| scheduling_body(state, ui, out));
}

/// The read-only scheduler values of the vault, a calibration checkbox, and where to change them.
fn scheduling_body(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(vault) = &state.vault else { return };
    let lang = &state.lang;
    if let Some(e) = &vault.settings_error {
        ui.colored_label(
            ui.visuals().error_fg_color,
            label_args(lang, "ui-settings-sched-toml-error", &[("error", e)]),
        );
    }
    let s = &vault.settings;
    Grid::new("settings")
        .num_columns(2)
        .spacing([32.0, 10.0])
        .show(ui, |ui| {
            ui.label(label(lang, "ui-settings-sched-default-scheduler"));
            ui.label(scheduler_name(s.scheduler));
            ui.end_row();
            ui.label(label(lang, "ui-settings-sched-target-retention"));
            ui.label(format!("{}", s.request_retention));
            ui.end_row();
            ui.label(label(lang, "ui-settings-sched-max-interval"));
            ui.label(s.maximum_interval_days.to_string());
            ui.end_row();
            ui.label(label(lang, "ui-settings-sched-fam-strength"));
            ui.label(if s.familiarity_strength > 0.0 {
                let val = s.familiarity_strength.to_string();
                label_args(
                    lang,
                    "ui-settings-sched-fam-strength-val",
                    &[("value", &val)],
                )
            } else {
                label(lang, "ui-settings-sched-off").into_owned()
            });
            ui.end_row();
            ui.label(label(lang, "ui-settings-sched-fam-threshold"));
            ui.label(if s.familiarity_threshold < 1.0 {
                let pct = (s.familiarity_threshold * 100.0).round().to_string();
                label_args(
                    lang,
                    "ui-settings-sched-fam-threshold-val",
                    &[("percent", &pct)],
                )
            } else {
                label(lang, "ui-settings-sched-off").into_owned()
            });
            ui.end_row();
            ui.label(label(lang, "ui-settings-sched-fsrs-weights"));
            let weights_key = if s.weights.is_some() {
                "ui-settings-sched-weights-custom"
            } else {
                "ui-settings-sched-weights-default"
            };
            ui.label(label(lang, weights_key));
            ui.end_row();
        });
    let mut calibrated = s.calibrated_start;
    if ui
        .checkbox(
            &mut calibrated,
            label(lang, "ui-settings-sched-calibrated-start"),
        )
        .on_hover_text(label(lang, "ui-settings-sched-calibrated-start-hint"))
        .changed()
    {
        out.push(Msg::Srs(crate::app_settings_ui::SrsMsg::CalibratedStart(
            calibrated,
        )));
    }
    ui.add_space(8.0);
    home_hero::prose(ui, label(lang, "ui-settings-sched-toml-note"));
}
