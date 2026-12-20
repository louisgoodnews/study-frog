//! The Builder half of the Prompts screen (EPIC-095 slice 3): the prompt graph of the run section, on a read-only canvas.
//! Nothing is added, moved or connected here: nodes, ports and edges are drawn as the graph stores them.

mod labels;
mod layout;
mod paint;
mod view;

use eframe::egui;

use crate::model::ui_language::label;
use crate::state::State;

/// The Builder: a line of help and the canvas, or a note that no graph is loaded yet.
pub fn draw(state: &State, ui: &mut egui::Ui) {
    let lang = &state.lang;
    match &state.prompt_run.graph {
        Some(graph) => {
            ui.label(label(lang, "graph-canvas-hint").into_owned());
            view::show(ui, lang, graph);
        }
        None => {
            ui.label(label(lang, "graph-canvas-empty").into_owned());
        }
    }
}
