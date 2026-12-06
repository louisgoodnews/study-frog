//! The speech-to-text model chooser, on the MiniLM step of the setup and on the settings screen (STORY-0320, DEC-0035).
//! Each option shows the facts of `choice_text`; the one chosen is marked, and the line below says which model is in use.
//! Drawing does no file access: the presence of the files comes from the wizard's last probe.

use eframe::egui;
use studyfrog_speech::choice::SpeechModel;
use studyfrog_speech::choice_text::{CHOOSER_ROWS, in_use_message, no_model_message};

use crate::msg::{Msg, MsgVault};
use crate::speech_choice::{chosen_of, in_use};
use crate::state::State;
use crate::view::kit;

/// The chooser: a heading, one option per model with its facts, then the model in use.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    kit::section(ui, "Speech-to-text model");
    ui.weak(
        "Choose the model that suits your computer and connection. Choosing downloads nothing.",
    );
    let chosen = chosen_of(&state.app);
    for row in CHOOSER_ROWS {
        ui.add_space(6.0);
        option(row.title, row.model, chosen, ui, out);
        ui.weak(format!(
            "Answer time for 10 seconds of speech: {}",
            row.answer_time
        ));
        ui.weak(format!("Download: {}", row.download));
        ui.weak(format!("Accuracy: {}", row.accuracy));
        ui.weak(format!("Memory: {}", row.memory));
        ui.weak(format!("Licence: {}", row.licence));
    }
    ui.add_space(8.0);
    match in_use(state) {
        Some(r) => ui.label(in_use_message(r.model, r.fallback)),
        None => ui.colored_label(ui.visuals().warn_fg_color, no_model_message()),
    };
}

/// One radio option; a click sends the choice.
fn option(
    title: &str,
    model: SpeechModel,
    chosen: SpeechModel,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if ui.radio(chosen == model, title).clicked() {
        out.push(Msg::Vault(MsgVault::SetSpeechModel(model)));
    }
}
