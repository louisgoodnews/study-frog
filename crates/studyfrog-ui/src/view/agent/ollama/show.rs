//! The details of a checked computer: the status, the setup steps, the audit and the model choices.

use super::*;

/// The details of a checked computer: its status, setup steps, audit and model suggestions.
pub(in crate::view::agent) fn show(
    state: &State,
    snap: &Snapshot,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.add_space(6.0);
    status_line(&snap.status, ui);
    if let Some(note) = &snap.status.note {
        ui.label(RichText::new(note).color(palette_of(ui).text_weak));
    }
    if let Some(e) = &snap.catalog_error {
        ui.colored_label(
            ui.visuals().error_fg_color,
            format!("The model list could not be read: {e}"),
        );
    }
    ui.add_space(6.0);
    kit::group(ui, "Setup steps", |ui| parts::guide(&snap.guide, ui));
    ui.add_space(6.0);
    kit::group(ui, "This computer", |ui| parts::audit(&snap.audit, ui));
    ui.add_space(6.0);
    kit::group(ui, "Models for this computer", |ui| {
        ui.label(
            RichText::new(
                "Ranked by fit: the first ones run best here. Sizes come from the catalog.",
            )
            .color(palette_of(ui).text_weak),
        );
        for s in &snap.suggestions {
            parts::suggestion_line(s, ui);
            use_button(state, &snap.status, &s.name, "", ui, out);
            ui.add_space(4.0);
        }
        if !snap.status.installed.is_empty() {
            ui.label(RichText::new("Installed in Ollama").strong());
            for i in &snap.status.installed {
                ui.horizontal(|ui| {
                    ui.label(format!("{} ({})", i.name, parts::bytes_text(i.size_bytes)));
                    use_button(state, &snap.status, &i.name, " (installed)", ui, out);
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
    suffix: &str,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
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
    let label = if is_local {
        "In use".to_owned()
    } else if testing == Some(name) {
        "Testing...".to_owned()
    } else {
        format!("Test and use {name}{suffix}")
    };
    let response = ui
        .add_enabled(reachable && !busy && !is_local, egui::Button::new(label).small())
        .on_disabled_hover_text("Start the Ollama service first; the test needs it.")
        .on_hover_text("Sends one short prompt to this model on this computer. If it answers, it becomes the local model.");
    if response.clicked() {
        send(out, OllamaMsg::Choose(name.to_owned()));
    }
}
