//! The steps of the open learn mode: the list of nodes and the form that adds one.

use eframe::egui::{self, ComboBox, RichText};
use studyfrog_service::learn_mode_store::kind_name;

use crate::learn_editor::{KINDS, LearnEditor, LearnMsg};
use crate::msg::Msg;

use super::send;

/// The nodes of the open mode, each with a Remove button, and the form that adds one.
pub(super) fn nodes(e: &LearnEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(4.0);
    ui.label(RichText::new("Nodes").strong());
    for n in &e.graph.nodes {
        ui.horizontal(|ui| {
            ui.monospace(&n.id);
            ui.label(format!("{} · {}", kind_name(n.kind), n.label));
            if ui
                .small_button("Remove")
                .on_hover_text("Removes this step, or this wire, from the mode.")
                .clicked()
            {
                send(out, LearnMsg::RemoveNode(n.id.clone()));
            }
        });
    }
    let mut kind = e.kind;
    let mut label = e.label.clone();
    ui.horizontal(|ui| {
        ComboBox::from_id_salt("learn-node-kind")
            .selected_text(kind_name(kind))
            .show_ui(ui, |ui| {
                for k in KINDS {
                    ui.selectable_value(&mut kind, k, kind_name(k));
                }
            });
        if kind != e.kind {
            send(out, LearnMsg::Kind(kind));
        }
        if ui
            .add(
                egui::TextEdit::singleline(&mut label)
                    .hint_text("label")
                    .desired_width(180.0),
            )
            .changed()
        {
            send(out, LearnMsg::Label(label));
        }
        if ui
            .button("Add node")
            .on_hover_text(
                "Adds a step of the chosen kind, labelled with the text typed (or its kind).",
            )
            .clicked()
        {
            send(out, LearnMsg::AddNode);
        }
    });
}
