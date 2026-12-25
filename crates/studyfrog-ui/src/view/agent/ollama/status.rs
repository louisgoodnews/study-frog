//! The status pill and sentence of Ollama, and the version text.

use super::*;
use crate::view::help::{tr, tr_args};

/// The status pill and sentence that say whether Ollama is missing, not running, has no models, or is ready.
pub(in crate::view::agent) fn status_line(status: &OllamaStatus, ui: &mut egui::Ui) {
    let pal = palette_of(ui);
    let (pill, color, text) = match status.state {
        OllamaState::Missing => (
            tr("ui-agent-ollama-pill-missing"),
            pal.danger,
            tr("ui-agent-ollama-msg-missing"),
        ),
        OllamaState::NotRunning => (
            tr("ui-agent-ollama-pill-not-running"),
            pal.danger,
            tr_args(
                "ui-agent-ollama-msg-not-running",
                &[("address", &status.address)],
            ),
        ),
        OllamaState::NoModels => (
            tr("ui-agent-ollama-pill-no-models"),
            pal.text_weak,
            tr_args(
                "ui-agent-ollama-msg-no-models",
                &[("version", &version_of(status))],
            ),
        ),
        OllamaState::Ready => (
            tr("ui-agent-ollama-pill-ready"),
            pal.success,
            tr_args(
                "ui-agent-ollama-msg-ready",
                &[
                    ("version", &version_of(status)),
                    ("count", &status.installed.len().to_string()),
                ],
            ),
        ),
    };
    ui.horizontal_wrapped(|ui| {
        kit::pill(ui, &pill, color);
        ui.label(text);
    });
}

/// The Ollama version as text, or a note that it is unknown.
fn version_of(status: &OllamaStatus) -> String {
    status
        .version
        .clone()
        .unwrap_or_else(|| tr("ui-agent-ollama-version-unknown"))
}
