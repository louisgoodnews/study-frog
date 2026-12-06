//! The speech downloads on the MiniLM step (STORY-0321): each offer with its size, source and licence before the click,
//! its state, and the button that starts it. Drawing this downloads nothing; only a click sends a message.

use eframe::egui;

use crate::msg::Msg;
use crate::state::State;
use crate::view::kit;
use crate::view::wizard::speech::SpeechMsg;
use crate::view::wizard::steps::size_text;
use crate::view::wizard::types::{SpeechItem, WizardMsg};

/// The section: a heading, the note that every download is optional and checked, then one block per offer.
pub fn section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    crate::speech_chooser::draw(state, ui, out);
    kit::section(ui, "Speech models");
    ui.weak("Optional. Nothing downloads until you click. Each file is checked against its SHA-256 digest before it is used.");
    let busy = state.wizard.downloading || state.wizard.speech.iter().any(|s| s.downloading);
    for (index, item) in state.wizard.speech.iter().enumerate() {
        ui.add_space(8.0);
        offer(index, item, busy, ui, out);
    }
}

/// One offer: what it is and where it comes from, its licence, and its state or its download button.
fn offer(index: usize, item: &SpeechItem, busy: bool, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let plan = &item.plan;
    let total: u64 = plan.files.iter().map(|(_, bytes)| *bytes).sum();
    ui.label(plan.title.as_str());
    ui.weak(format!(
        "From {}. {} in {} files.",
        plan.source_host,
        size_text(total),
        plan.files.len()
    ));
    ui.weak(format!("Licence: {}", plan.licence));
    if item.installed {
        ui.label("Installed in the models folder.");
        return;
    }
    if item.downloading {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Downloading. This can take a few minutes.");
        });
        return;
    }
    if let Some(e) = &item.error {
        ui.colored_label(
            ui.visuals().error_fg_color,
            format!("The download failed: {e}"),
        );
    }
    let label = if item.error.is_some() {
        "Try again"
    } else {
        "Download"
    };
    let button = egui::Button::new(format!(
        "{label} ({}, {})",
        size_text(total),
        plan.source_host
    ));
    if ui
        .add_enabled(!busy, button)
        .on_hover_text("Starts the download. Nothing is contacted before this click.")
        .on_disabled_hover_text("Another download is running.")
        .clicked()
    {
        out.push(Msg::Wizard(WizardMsg::Speech(SpeechMsg::Confirm(index))));
    }
}
