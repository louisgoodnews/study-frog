//! The MiniLM step of the wizard: what the model is, its download plan with each file's size, and the download
//! button. Nothing is contacted before the click (STORY-0212).
use eframe::egui;

use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::view::kit;
use crate::view::wizard::steps::size_text;
use crate::view::wizard::types::WizardMsg;

/// The MiniLM section: installed, or what it does and what it downloads, with the button that starts the download.
pub(super) fn minilm(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    kit::section(ui, &label(lang, "wizard-minilm-heading"));
    let w = &state.wizard;
    if w.minilm_installed {
        ui.label(label(lang, "wizard-minilm-installed"));
        return;
    }
    ui.weak(label(lang, "wizard-minilm-why"));
    let Some(plan) = &w.plan else {
        ui.weak(label(lang, "wizard-minilm-no-plan"));
        return;
    };
    ui.label(plan.title.as_str());
    let total: u64 = plan.files.iter().map(|(_, bytes)| *bytes).sum();
    let size = size_text(lang, total);
    let files = plan.files.len().to_string();
    ui.weak(label_args(
        lang,
        "wizard-minilm-plan",
        &[
            ("host", &plan.source_host),
            ("size", &size),
            ("files", &files),
        ],
    ));
    for (name, bytes) in &plan.files {
        let file_size = size_text(lang, *bytes);
        ui.weak(label_args(
            lang,
            "wizard-file-line",
            &[("name", name), ("size", &file_size)],
        ));
    }
    ui.add_space(6.0);
    if w.downloading {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(label(lang, "wizard-download-progress"));
        });
        return;
    }
    if let Some(e) = &w.download_error {
        let text = label_args(lang, "wizard-download-failed", &[("error", e)]);
        ui.colored_label(ui.visuals().error_fg_color, text);
    }
    let action = if w.download_error.is_some() {
        label(lang, "wizard-download-retry-button")
    } else {
        label(lang, "wizard-minilm-download-button")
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
    if ui
        .button(text)
        .on_hover_text(label(lang, "wizard-minilm-download-hint"))
        .clicked()
    {
        out.push(Msg::Wizard(WizardMsg::ConfirmMinilm));
    }
}
