//! The speech downloads on the MiniLM step (STORY-0321): each offer with its size, source and licence before the click,
//! its state, and the button that starts it. Drawing this downloads nothing; only a click sends a message.

use eframe::egui;

use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::view::kit;
use crate::view::wizard::speech::SpeechMsg;
use crate::view::wizard::steps::size_text;
use crate::view::wizard::types::{SpeechItem, WizardMsg};

/// The section: a heading, the note that every download is optional and checked, then one block per offer.
pub fn section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    crate::speech_chooser::draw(state, ui, out);
    kit::section(ui, &label(lang, "wizard-speech-heading"));
    ui.weak(label(lang, "wizard-speech-note"));
    let busy = state.wizard.downloading || state.wizard.speech.iter().any(|s| s.downloading);
    for (index, item) in state.wizard.speech.iter().enumerate() {
        ui.add_space(8.0);
        offer(state, index, item, busy, ui, out);
    }
}

/// One offer: what it is and where it comes from, its licence, and its state or its download button.
fn offer(
    state: &State,
    index: usize,
    item: &SpeechItem,
    busy: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    let plan = &item.plan;
    let total: u64 = plan.files.iter().map(|(_, bytes)| *bytes).sum();
    let size = size_text(lang, total);
    let files = plan.files.len().to_string();
    ui.label(plan.title.as_str());
    ui.weak(label_args(
        lang,
        "wizard-speech-source",
        &[
            ("host", &plan.source_host),
            ("size", &size),
            ("files", &files),
        ],
    ));
    ui.weak(label_args(
        lang,
        "wizard-speech-licence",
        &[("licence", &plan.licence)],
    ));
    if item.installed {
        ui.label(label(lang, "wizard-speech-installed"));
        return;
    }
    if item.downloading {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(label(lang, "wizard-download-progress"));
        });
        return;
    }
    if let Some(e) = &item.error {
        let text = label_args(lang, "wizard-download-failed", &[("error", e)]);
        ui.colored_label(ui.visuals().error_fg_color, text);
    }
    let action = if item.error.is_some() {
        label(lang, "wizard-download-retry-button")
    } else {
        label(lang, "wizard-speech-download-button")
    };
    let text = label_args(
        lang,
        "wizard-download-action",
        &[
            ("action", &action),
            ("size", &size),
            ("host", &plan.source_host),
        ],
    );
    let button = egui::Button::new(text);
    if ui
        .add_enabled(!busy, button)
        .on_hover_text(label(lang, "wizard-speech-download-hint"))
        .on_disabled_hover_text(label(lang, "wizard-speech-other-running"))
        .clicked()
    {
        out.push(Msg::Wizard(WizardMsg::Speech(SpeechMsg::Confirm(index))));
    }
}
