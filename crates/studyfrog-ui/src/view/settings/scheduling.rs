//! The Scheduling group of the settings: the read-only scheduler values and the calibration choice.

use super::*;

/// The scheduler settings the vault uses (read-only) and where to change them.
pub(super) fn scheduling(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    card_section(ui, "Scheduling", |ui| scheduling_body(state, ui, out));
}

/// The read-only scheduler values of the vault, a calibration checkbox, and where to change them.
fn scheduling_body(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(vault) = &state.vault else { return };
    if let Some(e) = &vault.settings_error {
        ui.colored_label(
            ui.visuals().error_fg_color,
            format!("studyfrog.toml is not used: {e}"),
        );
    }
    let s = &vault.settings;
    Grid::new("settings")
        .num_columns(2)
        .spacing([32.0, 10.0])
        .show(ui, |ui| {
            ui.label("Default scheduler");
            ui.label(scheduler_name(s.scheduler));
            ui.end_row();
            ui.label("Target retention (FSRS)");
            ui.label(format!("{}", s.request_retention));
            ui.end_row();
            ui.label("Maximum interval (days)");
            ui.label(s.maximum_interval_days.to_string());
            ui.end_row();
            ui.label("Familiarity strength");
            ui.label(if s.familiarity_strength > 0.0 {
                format!("{} (0 switches it off)", s.familiarity_strength)
            } else {
                "off".to_owned()
            });
            ui.end_row();
            ui.label("Familiarity threshold");
            ui.label(if s.familiarity_threshold < 1.0 {
                format!(
                    "{} % (due items above it are left out)",
                    (s.familiarity_threshold * 100.0).round()
                )
            } else {
                "off".to_owned()
            });
            ui.end_row();
            ui.label("FSRS weights");
            ui.label(if s.weights.is_some() {
                "custom"
            } else {
                "published defaults"
            });
            ui.end_row();
        });
    let mut calibrated = s.calibrated_start;
    if ui
        .checkbox(
            &mut calibrated,
            "Calibrate a new card's starting difficulty from my earlier answers",
        )
        .on_hover_text("On: the first rating of a new card starts from your own answer times, once you have timed answers. Off: the scheduler's standard starting difficulty.")
        .changed()
    {
        out.push(Msg::Srs(crate::app_settings_ui::SrsMsg::CalibratedStart(calibrated)));
    }
    ui.add_space(8.0);
    ui.weak("Edit studyfrog.toml in the vault folder, and _stack.toml next to a stack, to change these (familiarity_strength, familiarity_threshold, and familiarity = false to switch it off for one stack).");
}
