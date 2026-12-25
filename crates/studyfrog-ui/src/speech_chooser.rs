//! The speech-to-text model chooser, on the MiniLM step of the setup and on the settings screen (STORY-0320, DEC-0035).
//! Each option shows the facts of `choice_text`; the one chosen is marked, and the line below says which model is in use.
//! Drawing does no file access: the presence of the files comes from the wizard's last probe.

use eframe::egui;
use studyfrog_config::wizard::Step;
use studyfrog_speech::choice::SpeechModel;
use studyfrog_speech::choice_text::{CHOOSER_KEYS, in_use_key, name_key, no_model_key};

use crate::model::ui_language::{label, label_args};
use crate::msg::{Msg, MsgVault};
use crate::speech_choice::{chosen_of, in_use};
use crate::state::State;
use crate::view::kit;
use crate::view::wizard::types::WizardMsg;

/// The chooser: a heading, one option per model with its facts, then the model in use.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    kit::section(ui, &label(lang, "speech-chooser-heading"));
    ui.weak(label(lang, "speech-chooser-subtitle"));
    let chosen = chosen_of(&state.app);
    for row in CHOOSER_KEYS {
        ui.add_space(6.0);
        option(&label(lang, row.title), row.model, chosen, ui, out);
        for (fact_key, value_key) in [
            ("speech-chooser-answer-time", row.answer_time),
            ("speech-chooser-download", row.download),
            ("speech-chooser-accuracy", row.accuracy),
            ("speech-chooser-memory", row.memory),
            ("speech-chooser-licence", row.licence),
        ] {
            let value = label(lang, value_key);
            ui.weak(label_args(lang, fact_key, &[("value", &value)]));
        }
    }
    ui.add_space(8.0);
    match in_use(state) {
        Some(r) => {
            let name = label(lang, name_key(r.model));
            ui.label(label_args(
                lang,
                in_use_key(r.fallback),
                &[("model", &name)],
            ));
        }
        None => {
            ui.colored_label(ui.visuals().warn_fg_color, label(lang, no_model_key()));
        }
    }
    let missing = !CHOOSER_KEYS
        .iter()
        .all(|k| state.wizard.speech_present.contains(&k.model));
    if !state.wizard.open && (in_use(state).is_none() || missing) {
        ui.add_space(4.0);
        if ui
            .button(label(lang, "speech-chooser-open-setup"))
            .on_hover_text(label(lang, "speech-chooser-open-setup-hint"))
            .clicked()
        {
            out.push(Msg::Wizard(WizardMsg::OpenAt(Step::Minilm)));
        }
    }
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
