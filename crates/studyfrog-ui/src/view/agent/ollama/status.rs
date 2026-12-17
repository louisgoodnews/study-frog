//! The status pill and sentence of Ollama, and the version text.

use super::*;

/// The status pill and sentence that say whether Ollama is missing, not running, has no models, or is ready.
pub(in crate::view::agent) fn status_line(status: &OllamaStatus, ui: &mut egui::Ui) {
    let pal = palette_of(ui);
    let (pill, color, text) = match status.state {
        OllamaState::Missing => (
            "missing",
            pal.danger,
            "Ollama is not installed on this computer.".to_owned(),
        ),
        OllamaState::NotRunning => (
            "not running",
            pal.danger,
            format!("Ollama is installed but not running at {}.", status.address),
        ),
        OllamaState::NoModels => (
            "no models",
            pal.text_weak,
            format!(
                "Ollama {} is running and has no models yet.",
                version_of(status)
            ),
        ),
        OllamaState::Ready => (
            "ready",
            pal.success,
            format!(
                "Ollama {} is ready with {} model(s).",
                version_of(status),
                status.installed.len()
            ),
        ),
    };
    ui.horizontal_wrapped(|ui| {
        kit::pill(ui, pill, color);
        ui.label(text);
    });
}

/// The Ollama version as text, or a note that it is unknown.
fn version_of(status: &OllamaStatus) -> String {
    status
        .version
        .clone()
        .unwrap_or_else(|| "(version unknown)".to_owned())
}
