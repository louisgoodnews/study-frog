//! The Builder half of the Prompts screen (EPIC-095 slices 3 and 4, removal and undo): the prompt graph of the run section,
//! on a canvas. The palette adds nodes, the canvas moves them and connects their ports, and the controls remove and undo;
//! every change goes through `prompt_edit`.

mod controls;
mod drag;
mod file_text;
mod hit;
mod labels;
mod layout;
mod mark;
mod paint;
mod palette;
mod toolbar;
mod select;
mod view;

use eframe::egui;
use studyfrog_core::prompt_graph::fault_key::key_and_args;
use studyfrog_core::prompt_graph::validate::GraphError;

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::state::State;

/// The Builder: the toolbar of saved prompts, then a line of help, the palette, any refused change, and the canvas; or a
/// note that no graph is loaded yet.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    toolbar::show(ui, state, out);
    match &state.prompt_run.graph {
        Some(graph) => {
            ui.label(label(lang, "graph-canvas-hint").into_owned());
            ui.label(label(lang, "graph-edit-hint").into_owned());
            ui.label(label(lang, "graph-edit-select-hint").into_owned());
            palette::show(ui, lang, out);
            controls::show(ui, lang, &state.prompt_edit, out);
            controls::keys(ui, &state.prompt_edit, out);
            refusal(ui, lang, state.prompt_edit.error.as_ref());
            let selection = state.prompt_edit.selection.as_ref();
            view::show(ui, lang, graph, selection, out);
        }
        None => {
            ui.label(label(lang, "graph-canvas-empty").into_owned());
        }
    }
}

/// The refused change, if any: its catalogue message, named by the graph fault's key and arguments.
fn refusal(ui: &mut egui::Ui, lang: &LangState, error: Option<&GraphError>) {
    let Some(error) = error else {
        return;
    };
    let (key, args) = key_and_args(error);
    let pairs: Vec<(&str, &str)> = args
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect();
    let why = label_args(lang, key, &pairs);
    let text = label_args(lang, "graph-edit-refused", &[("why", why.as_str())]);
    ui.colored_label(ui.visuals().error_fg_color, text);
}
