//! The wires of the open learn mode: the list, and the form that adds one from a step to another.

use eframe::egui::{self, ComboBox, RichText};

use crate::learn_editor::{LearnEditor, LearnMsg, WHENS};
use crate::msg::Msg;
use crate::view::games::{ui_text, ui_text_args};

use super::send;

/// The wires of the open mode, each with a Remove button, and the form that adds one.
pub(super) fn wires(e: &LearnEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(4.0);
    ui.label(RichText::new(ui_text("ui-editor-learn-wires")).strong());
    for (i, w) in e.graph.edges.iter().enumerate() {
        ui.horizontal(|ui| {
            let when = w
                .when
                .as_deref()
                .map(|c| {
                    format!(
                        " {}",
                        ui_text_args("ui-editor-learn-wire-when", &[("condition", c)])
                    )
                })
                .unwrap_or_default();
            ui.monospace(format!("{} -> {}{when}", w.from, w.to));
            if ui
                .small_button(ui_text("ui-editor-learn-remove"))
                .on_hover_text(ui_text("ui-editor-learn-remove-hint"))
                .clicked()
            {
                send(out, LearnMsg::RemoveWire(i));
            }
        });
    }
    let ids: Vec<String> = e.graph.nodes.iter().map(|n| n.id.clone()).collect();
    let mut from = e.from.clone();
    let mut to = e.to.clone();
    let mut when = e.when.clone();
    ui.horizontal(|ui| {
        pick_node(
            ui,
            "learn-from",
            &ui_text("ui-editor-learn-wire-from"),
            &ids,
            &mut from,
        );
        pick_node(
            ui,
            "learn-to",
            &ui_text("ui-editor-learn-wire-to"),
            &ids,
            &mut to,
        );
        let plain = ui_text("ui-editor-learn-wire-plain");
        ComboBox::from_id_salt("learn-when")
            .selected_text(if when.is_empty() {
                plain.as_str()
            } else {
                when.as_str()
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut when, String::new(), plain.as_str());
                for c in WHENS {
                    ui.selectable_value(&mut when, c.to_owned(), c);
                }
            });
        if ui
            .button(ui_text("ui-editor-learn-add-wire"))
            .on_hover_text(ui_text("ui-editor-learn-add-wire-hint"))
            .clicked()
        {
            send(out, LearnMsg::AddWire);
        }
    });
    if from != e.from {
        send(out, LearnMsg::From(from));
    }
    if to != e.to {
        send(out, LearnMsg::To(to));
    }
    if when != e.when {
        send(out, LearnMsg::When(when));
    }
}

/// A drop-down of the step ids, showing the hint until one is picked.
fn pick_node(ui: &mut egui::Ui, salt: &str, hint: &str, ids: &[String], value: &mut String) {
    ComboBox::from_id_salt(salt)
        .selected_text(if value.is_empty() {
            hint
        } else {
            value.as_str()
        })
        .show_ui(ui, |ui| {
            for id in ids {
                ui.selectable_value(value, id.clone(), id);
            }
        });
}
