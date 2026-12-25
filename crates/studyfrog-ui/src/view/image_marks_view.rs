//! Modal overlay for annotating a vault picture copy (EPIC-094 slice 4).

use eframe::egui::{self, Align2, Key, TextEdit, vec2};

use crate::image_marks_ui::{AnnotateEdit, MarkTool};
use crate::model::ui_language::label;
use crate::msg::{Msg, MsgImport};
use crate::state::State;
use crate::view::image::rotate_keys;
use crate::view::image_marks_paint::{canvas, canvas_id};

/// Draws the annotation dialog when annotation mode is active in `state.picture_edit.annotate`.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(edit) = &state.picture_edit.annotate else {
        return;
    };
    if handle_keys(ui, edit, out) {
        return;
    }
    let title = label(&state.lang, "picture-annotate");
    egui::Window::new(title.as_ref())
        .id(egui::Id::unique("studyfrog-annotate-window"))
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .show(ui.ctx(), |ui| body(state, edit, ui, out));
}

/// Handles `Escape` cancel and, when no text field is focused, `1`/`2`/`3`, `Ctrl+Z`, `Enter`, `[`/`]`.
fn handle_keys(ui: &egui::Ui, edit: &AnnotateEdit, out: &mut Vec<Msg>) -> bool {
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        out.push(Msg::Import(MsgImport::AnnotateCancel));
        return true;
    }
    if ui.ctx().egui_wants_keyboard_input() {
        return false;
    }
    if rotate_keys(ui, &edit.path, out) {
        return false;
    }
    if ui.input(|i| i.modifiers.command && i.key_pressed(Key::Z)) {
        out.push(Msg::Import(MsgImport::AnnotateUndo));
        return false;
    }
    for (key, tool) in [
        (Key::Num1, MarkTool::Box),
        (Key::Num2, MarkTool::Arrow),
        (Key::Num3, MarkTool::Text),
    ] {
        if ui.input(|i| i.key_pressed(key)) {
            out.push(Msg::Import(MsgImport::AnnotateTool(tool)));
        }
    }
    let canvas_focused = ui.ctx().memory(|m| m.has_focus(canvas_id()));
    if !canvas_focused && !edit.marks.is_empty() && ui.input(|i| i.key_pressed(Key::Enter)) {
        out.push(Msg::Import(MsgImport::AnnotateConfirm));
        return true;
    }
    false
}

/// Renders the tool buttons, label input, canvas, and save/cancel controls.
fn body(state: &State, edit: &AnnotateEdit, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.weak(label(&state.lang, "picture-annotate-hint").as_ref());
    ui.add_space(4.0);
    let has_marks = !edit.marks.is_empty();
    ui.horizontal(|ui| {
        for (tool, key) in [
            (MarkTool::Box, "picture-annotate-box"),
            (MarkTool::Arrow, "picture-annotate-arrow"),
            (MarkTool::Text, "picture-annotate-text"),
        ] {
            if ui
                .selectable_label(edit.tool == tool, label(&state.lang, key).as_ref())
                .clicked()
            {
                out.push(Msg::Import(MsgImport::AnnotateTool(tool)));
            }
        }
        let undo = egui::Button::new(label(&state.lang, "picture-annotate-undo").as_ref());
        if ui
            .add_enabled(has_marks, undo)
            .on_hover_text(label(&state.lang, "picture-annotate-undo-hint").as_ref())
            .clicked()
        {
            out.push(Msg::Import(MsgImport::AnnotateUndo));
        }
        let clear = egui::Button::new(label(&state.lang, "picture-annotate-clear").as_ref());
        if ui
            .add_enabled(has_marks, clear)
            .on_hover_text(label(&state.lang, "picture-annotate-clear-hint").as_ref())
            .clicked()
        {
            out.push(Msg::Import(MsgImport::AnnotateClear));
        }
    });
    ui.horizontal(|ui| {
        let lbl = ui.label(label(&state.lang, "picture-annotate-label").as_ref());
        let mut txt = edit.label_text.clone();
        if ui
            .add(TextEdit::singleline(&mut txt).desired_width(200.0))
            .labelled_by(lbl.id)
            .changed()
        {
            out.push(Msg::Import(MsgImport::AnnotateLabel(txt)));
        }
    });
    ui.add_space(4.0);
    canvas(&state.lang, ui, edit, out);
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let save = egui::Button::new(label(&state.lang, "picture-annotate-confirm").as_ref());
        if ui
            .add_enabled(has_marks, save)
            .on_hover_text(label(&state.lang, "picture-annotate-save-hint").as_ref())
            .clicked()
        {
            out.push(Msg::Import(MsgImport::AnnotateConfirm));
        }
        if ui
            .button(label(&state.lang, "common-cancel").as_ref())
            .on_hover_text(label(&state.lang, "picture-annotate-cancel-hint").as_ref())
            .clicked()
        {
            out.push(Msg::Import(MsgImport::AnnotateCancel));
        }
    });
}
