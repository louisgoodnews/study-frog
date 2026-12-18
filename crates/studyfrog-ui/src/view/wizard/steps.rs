//! The body of each wizard step (STORY-0212, TASK-0299). The local-model step is the Ollama panel of STORY-0206.
//! The remote-provider step is opt-in and says that scored text leaves the machine. The MiniLM step is in
//! `steps/minilm.rs`.

mod minilm;
mod summary;

use eframe::egui::{self, RichText};
use studyfrog_config::wizard::{self as flow, Installed, Step, Wizard};
use summary::summary;

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::{Msg, MsgVault};
use crate::state::{Screen, State};
use crate::theme::palette_of;
use crate::view::kit;
use crate::view::wizard::types::WizardMsg;

/// The body of the step the wizard is on.
pub fn body(
    state: &State,
    current: &Wizard,
    installed: &Installed,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    match flow::current(current) {
        Step::LocalModel => local(state, ui, out),
        Step::RemoteProvider => remote(state, ui, out),
        Step::Minilm => minilm::minilm(state, ui, out),
        Step::Vault | Step::Summary => summary(state, current, installed, ui),
    }
}

/// Draws the local-model section of the assistant wizard: its heading and note, the suggested models and the Ollama panel.
fn local(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    kit::section(ui, &label(lang, "wizard-local-heading"));
    ui.label(RichText::new(label(lang, "wizard-local-note")).color(palette_of(ui).text_weak));
    kit::section(ui, &label(lang, "wizard-local-suggested-heading"));
    crate::view::wizard::pull_view::draw(state, ui, out);
    ui.add_space(8.0);
    crate::view::agent::ollama::panel(state, ui, out);
}

/// Draws the remote-model section of the assistant wizard with its warning, and a button that finishes the wizard and opens the assistant.
fn remote(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    kit::section(ui, &label(lang, "wizard-remote-heading"));
    ui.label(RichText::new(label(lang, "wizard-remote-warning")).color(palette_of(ui).warning));
    ui.weak(label(lang, "wizard-remote-off-note"));
    if ui
        .button(label(lang, "wizard-remote-open-button"))
        .on_hover_text(label(lang, "wizard-remote-open-hint"))
        .clicked()
    {
        out.push(Msg::Wizard(WizardMsg::Finish));
        out.push(Msg::Vault(MsgVault::Navigate(Screen::Agent)));
    }
}

/// A size as the models are listed, in megabytes with one decimal.
pub fn size_text(lang: &LangState, bytes: u64) -> String {
    let megabytes = format!("{:.1}", bytes as f64 / 1_000_000.0);
    label_args(lang, "wizard-size-megabytes", &[("megabytes", &megabytes)])
}
