//! The details of a checked computer: the status, the setup steps, the audit and the model choices.

use super::*;
use crate::model::ui_language::{label, label_args};

/// The details of a checked computer: its status, setup steps, audit and model suggestions.
pub(in crate::view::agent) fn show(
    state: &State,
    snap: &Snapshot,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    ui.add_space(6.0);
    status_line(&snap.status, ui);
    if let Some(note) = &snap.status.note {
        ui.label(RichText::new(note).color(palette_of(ui).text_weak));
    }
    if let Some(e) = &snap.catalog_error {
        ui.colored_label(
            ui.visuals().error_fg_color,
            label_args(lang, "ui-agent-ollama-catalog-error", &[("error", e)]),
        );
    }
    ui.add_space(6.0);
    kit::group(ui, &label(lang, "ui-agent-ollama-setup-steps"), |ui| {
        parts::guide(lang, &snap.guide, ui)
    });
    ui.add_space(6.0);
    kit::group(ui, &label(lang, "ui-agent-ollama-this-computer"), |ui| {
        parts::audit(lang, &snap.audit, ui)
    });
    ui.add_space(6.0);
    kit::group(ui, &label(lang, "ui-agent-ollama-models"), |ui| {
        ui.label(
            RichText::new(label(lang, "ui-agent-ollama-models-hint"))
                .color(palette_of(ui).text_weak),
        );
        for s in &snap.suggestions {
            parts::suggestion_line(lang, s, ui);
            use_button(state, &snap.status, &s.name, false, ui, out);
            ui.add_space(4.0);
        }
        if !snap.status.installed.is_empty() {
            ui.label(RichText::new(label(lang, "ui-agent-ollama-installed-heading")).strong());
            for i in &snap.status.installed {
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "{} ({})",
                        i.name,
                        parts::bytes_text(lang, i.size_bytes)
                    ));
                    use_button(state, &snap.status, &i.name, true, ui, out);
                });
            }
        }
    });
}

/// The button that tests a model and makes it the local model; off while Ollama cannot be reached.
fn use_button(
    state: &State,
    status: &OllamaStatus,
    name: &str,
    installed: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    let testing = state.agent.ollama.testing.as_deref();
    let reachable = matches!(status.state, OllamaState::NoModels | OllamaState::Ready);
    let is_local = state.agent.selected.as_deref() == Some(LOCAL_NAME)
        && state
            .agent
            .connections
            .providers
            .iter()
            .any(|p| p.name == LOCAL_NAME && p.model == name);
    let busy = testing.is_some();
    let btn_label = if is_local {
        label(lang, "ui-agent-ollama-in-use").into_owned()
    } else if testing == Some(name) {
        label(lang, "ui-agent-ollama-testing").into_owned()
    } else if installed {
        label_args(
            lang,
            "ui-agent-ollama-test-and-use-installed",
            &[("name", name)],
        )
    } else {
        label_args(lang, "ui-agent-ollama-test-and-use", &[("name", name)])
    };
    let response = ui
        .add_enabled(
            reachable && !busy && !is_local,
            egui::Button::new(btn_label).small(),
        )
        .on_disabled_hover_text(label(lang, "ui-agent-ollama-disabled-hint").into_owned())
        .on_hover_text(label(lang, "ui-agent-ollama-use-hint").into_owned());
    if response.clicked() {
        send(out, OllamaMsg::Choose(name.to_owned()));
    }
}
