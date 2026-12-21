//! The graph run of the prompt run (EPIC-095 slice 5): load a graph file, and pick the branch of a condition when no
//! file is attached. The graph is sent with "Show what will be sent", as a library prompt is.

use eframe::egui::{self, RichText};

use super::send::send;
use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::prompt_run::PromptRunMsg;
use crate::state::State;
use crate::view::widgets::text_field;

/// Draws the graph file box, the load button, and the branch choice when a condition asks for one.
pub(in super::super) fn controls(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let run = &state.prompt_run;
    let lang = &state.lang;
    ui.label(RichText::new(label(lang, "graph-run-heading")).strong());
    let path_label = label(lang, "graph-run-path-label").into_owned();
    let path_hint = label(lang, "graph-run-path-hint").into_owned();
    if let Some(text) = text_field(ui, &path_label, &run.graph_path, &path_hint, 1) {
        send(out, PromptRunMsg::GraphPath(text));
    }
    ui.horizontal(|ui| {
        let load = label(lang, "graph-run-load").into_owned();
        let hint = label(lang, "graph-run-load-hint").into_owned();
        if ui
            .add_enabled(!run.busy, egui::Button::new(load))
            .on_hover_text(hint)
            .clicked()
        {
            send(out, PromptRunMsg::LoadGraph);
        }
        if let Some(graph) = &run.graph {
            ui.label(label_args(lang, "graph-run-loaded", &[("name", graph.name.as_str())]));
        }
    });
    if let Some(node) = &run.branch_ask {
        ui.label(label_args(lang, "graph-run-branch-needed", &[("node", node.as_str())]));
        ui.horizontal(|ui| {
            for (port, key) in [(0, "graph-run-branch-first"), (1, "graph-run-branch-second")] {
                let hint = label(lang, &format!("{key}-hint")).into_owned();
                if ui.button(label(lang, key).into_owned()).on_hover_text(hint).clicked() {
                    send(out, PromptRunMsg::Branch(port));
                    send(out, PromptRunMsg::Prepare);
                }
            }
        });
    }
}
