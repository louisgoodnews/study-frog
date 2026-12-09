use eframe::egui::{self, Color32};
use studyfrog_config::wizard::{self as flow, Installed, Status, Step, Wizard};

use crate::model::ui_language::label;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;
use crate::view::wizard::types::title_key;

/// What is set up and what was skipped, one row per step.
pub(super) fn summary(state: &State, current: &Wizard, installed: &Installed, ui: &mut egui::Ui) {
    let lang = &state.lang;
    kit::section(ui, &label(lang, "wizard-summary-heading"));
    ui.weak(label(lang, "wizard-summary-note"));
    for step in [
        Step::Vault,
        Step::LocalModel,
        Step::RemoteProvider,
        Step::Minilm,
    ] {
        let status = flow::status(step, installed, current);
        ui.horizontal(|ui| {
            ui.label(label(lang, title_key(step)));
            let color = status_color(ui, status);
            kit::pill(ui, &label(lang, status_key(status)), color);
        });
    }
}

/// The key of the word that says where a step stands: open, set up, skipped or not set up.
fn status_key(status: Status) -> &'static str {
    match status {
        Status::Current => "wizard-status-current",
        Status::Done => "wizard-status-done",
        Status::Skipped => "wizard-status-skipped",
        Status::Pending => "wizard-status-pending",
    }
}

/// The colour of the pill that shows a step's status.
fn status_color(ui: &egui::Ui, status: Status) -> Color32 {
    let pal = palette_of(ui);
    match status {
        Status::Done => pal.success,
        Status::Current => pal.accent,
        Status::Skipped | Status::Pending => pal.text_weak,
    }
}
