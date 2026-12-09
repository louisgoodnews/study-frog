//! The suggested Ollama model on the local-model step (STORY-0212): what is downloaded, its size and where it comes from,
//! shown before the click; then the progress, the failure and the retry. Ollama checks each file's digest itself.

use eframe::egui;
use studyfrog_service::ollama::client::{DEFAULT_ADDRESS, OllamaState};
use studyfrog_service::ollama::pull::LIBRARY_HOST;

use crate::agent_types::ollama::Snapshot;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::view::wizard::pull::pick_of;
use crate::view::wizard::steps::size_text;
use crate::view::wizard::types::WizardMsg;

/// The download of the suggested model, shown above the Ollama panel.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let Some(snap) = state.agent.ollama.snapshot.as_deref() else {
        ui.weak(label(lang, "wizard-ollama-check-first"));
        return;
    };
    let Some(pick) = pick_of(snap) else {
        ui.weak(no_pick_text(lang, snap));
        return;
    };
    ui.strong(label_args(
        lang,
        "wizard-ollama-suggested",
        &[("name", &pick.name)],
    ));
    ui.weak(pick.reason.as_str());
    let size = match pick.download_bytes {
        Some(bytes) => label_args(
            lang,
            "wizard-size-about",
            &[("size", &size_text(lang, bytes))],
        ),
        None => label(lang, "wizard-size-unknown").into_owned(),
    };
    ui.weak(label_args(
        lang,
        "wizard-ollama-source",
        &[
            ("size", &size),
            ("address", DEFAULT_ADDRESS),
            ("host", LIBRARY_HOST),
        ],
    ));
    ui.weak(label(lang, "wizard-ollama-digest-note"));
    ui.add_space(6.0);
    if state.wizard.pulling {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(label(lang, "wizard-ollama-pulling"));
        });
        return;
    }
    if let Some(e) = &state.wizard.pull_error {
        let text = label_args(lang, "wizard-download-failed", &[("error", e)]);
        ui.colored_label(ui.visuals().error_fg_color, text);
    }
    let action = if state.wizard.pull_error.is_some() {
        label(lang, "wizard-download-retry-button")
    } else {
        label(lang, "wizard-ollama-download-button")
    };
    let text = label_args(
        lang,
        "wizard-download-action",
        &[("action", &action), ("size", &size), ("host", LIBRARY_HOST)],
    );
    if ui
        .button(text)
        .on_hover_text(label(lang, "wizard-ollama-download-hint"))
        .clicked()
    {
        out.push(Msg::Wizard(WizardMsg::ConfirmPull));
    }
}

/// Why no model is offered: Ollama does not answer, or nothing that is not installed fits this computer.
fn no_pick_text(lang: &LangState, snap: &Snapshot) -> String {
    match snap.status.state {
        OllamaState::Ready | OllamaState::NoModels => {
            label(lang, "wizard-ollama-no-pick").into_owned()
        }
        _ => label(lang, "wizard-ollama-no-answer").into_owned(),
    }
}
