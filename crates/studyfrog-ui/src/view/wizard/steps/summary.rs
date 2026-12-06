use eframe::egui::{self, Color32};
use studyfrog_config::wizard::{self as flow, Installed, Status, Step, Wizard};

use crate::theme::palette_of;
use crate::view::kit;
use crate::view::wizard::types::title_of;

/// What is set up and what was skipped, one row per step.
pub(super) fn summary(current: &Wizard, installed: &Installed, ui: &mut egui::Ui) {
    kit::section(ui, "Summary");
    ui.weak("What is set up on this computer and what you skipped. Settings runs the setup again.");
    for step in [
        Step::Vault,
        Step::LocalModel,
        Step::RemoteProvider,
        Step::Minilm,
    ] {
        let status = flow::status(step, installed, current);
        ui.horizontal(|ui| {
            ui.label(title_of(step));
            let color = status_color(ui, status);
            kit::pill(ui, status_word(status), color);
        });
    }
}

/// The word that says where a step stands: open, set up, skipped or not set up.
fn status_word(status: Status) -> &'static str {
    match status {
        Status::Current => "Open now",
        Status::Done => "Set up",
        Status::Skipped => "Skipped",
        Status::Pending => "Not set up",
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
