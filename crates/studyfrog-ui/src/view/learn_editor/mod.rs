//! The learn-mode editor's form (STORY-0198): the stored modes, the nodes and wires of the open one, the points
//! that stop it being saved, and the save. Every control sends a message; nothing here changes the editor.

use eframe::egui;

use crate::learn_editor::{LearnEditor, LearnMsg};
use crate::modal::ModalMsg;
use crate::msg::Msg;
use crate::view::games::ui_text;

pub mod canvas;
mod modes;
mod nodes;
mod points;
pub mod report;
mod wires;

use self::modes::{name_row, stored};
use self::nodes::nodes;
use self::points::points;
use self::wires::wires;

/// Queues a learn-mode message for the update loop.
fn send(out: &mut Vec<Msg>, m: LearnMsg) {
    out.push(Msg::Learn(m));
}

/// The learn-mode dialog's contents.
pub fn draw(e: &LearnEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    // The form is taller than a small window: it scrolls inside the dialog, which stays within the window.
    let max = (ui.ctx().content_rect().height() * 0.85).max(240.0);
    ui.set_height(max);
    egui::ScrollArea::vertical()
        .max_height(max)
        .auto_shrink([false, true])
        .show(ui, |ui| body(e, ui, out));
}

/// The heading, the stored modes, the name, the canvas, the steps and wires, the points and the save.
fn body(e: &LearnEditor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        ui.heading(ui_text("ui-editor-learn-heading"));
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if ui
                .button(ui_text("ui-editor-learn-close"))
                .on_hover_text(ui_text("ui-editor-learn-close-hint"))
                .clicked()
            {
                out.push(Msg::Modal(ModalMsg::Close));
            }
        });
    });
    ui.weak(ui_text("ui-editor-learn-intro"));
    ui.add_space(6.0);
    stored(e, ui, out);
    ui.separator();
    name_row(e, ui, out);
    canvas::draw(e, ui, out);
    nodes(e, ui, out);
    wires(e, ui, out);
    ui.separator();
    points(e, ui);
    report::section(e, ui, out);
    ui.horizontal(|ui| {
        if ui
            .add_enabled(
                e.reasons.is_empty(),
                egui::Button::new(ui_text("ui-editor-learn-save")),
            )
            .on_hover_text(ui_text("ui-editor-learn-save-hint"))
            .clicked()
        {
            send(out, LearnMsg::Save);
        }
        if ui
            .add_enabled(
                e.file.is_some() && e.reasons.is_empty(),
                egui::Button::new(ui_text("ui-editor-learn-start")),
            )
            .on_hover_text(ui_text("ui-editor-learn-start-hint"))
            .clicked()
        {
            send(out, LearnMsg::Start);
        }
        if let Some(n) = &e.notice {
            ui.label(n);
        }
    });
}
