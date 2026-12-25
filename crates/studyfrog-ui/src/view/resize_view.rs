//! Modal overlay for resizing a vault picture copy (EPIC-094 slice 3).

use eframe::egui::{self, Align2, TextEdit, vec2};
use studyfrog_service::image_edit::Resample;

use crate::model::ui_language::label;
use crate::msg::{Msg, MsgImport};
use crate::resize_geometry::{self, ResizeEdit};
use crate::state::State;
use crate::view::image::rotate_keys;

/// Draws the resize dialog when resize mode is active in `state.picture_edit.resize`.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(edit) = &state.picture_edit.resize else {
        return;
    };
    let valid = resize_geometry::parsed_dimensions(edit).is_some();
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        out.push(Msg::Import(MsgImport::ResizeCancel));
        return;
    }
    let cancel_key = egui::Id::unique("studyfrog-resize-cancel-id");
    let cancel_focused = ui
        .ctx()
        .data(|d| d.get_temp::<egui::Id>(cancel_key))
        .is_some_and(|id| ui.ctx().memory(|m| m.has_focus(id)));
    if valid && !cancel_focused && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        out.push(Msg::Import(MsgImport::ResizeConfirm));
        return;
    }
    rotate_keys(ui, &edit.path, out);
    let title = label(&state.lang, "picture-resize");
    egui::Window::new(title.as_ref())
        .id(egui::Id::unique("studyfrog-resize-window"))
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .show(ui.ctx(), |ui| body(state, edit, valid, ui, out));
}

/// Renders the width/height inputs, options, preview size, and confirm/cancel controls.
fn body(state: &State, edit: &ResizeEdit, valid: bool, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.weak(label(&state.lang, "picture-resize-hint").as_ref());
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let wl = ui.label(label(&state.lang, "picture-resize-width").as_ref());
        let mut width = edit.width.clone();
        if ui
            .add(TextEdit::singleline(&mut width).desired_width(80.0))
            .labelled_by(wl.id)
            .changed()
        {
            out.push(Msg::Import(MsgImport::ResizeWidth(width)));
        }
        let hl = ui.label(label(&state.lang, "picture-resize-height").as_ref());
        let mut height = edit.height.clone();
        if ui
            .add(TextEdit::singleline(&mut height).desired_width(80.0))
            .labelled_by(hl.id)
            .changed()
        {
            out.push(Msg::Import(MsgImport::ResizeHeight(height)));
        }
    });
    let mut keep = edit.keep_aspect;
    if ui
        .checkbox(
            &mut keep,
            label(&state.lang, "picture-resize-keep-aspect").as_ref(),
        )
        .changed()
    {
        out.push(Msg::Import(MsgImport::ResizeKeepAspect(keep)));
    }
    ui.horizontal(|ui| {
        for (filter, key) in [
            (Resample::Lanczos3, "picture-resize-filter-lanczos"),
            (Resample::Nearest, "picture-resize-filter-nearest"),
        ] {
            if ui
                .radio(edit.filter == filter, label(&state.lang, key).as_ref())
                .clicked()
                && edit.filter != filter
            {
                out.push(Msg::Import(MsgImport::ResizeFilter(filter)));
            }
        }
    });
    if let Some((pw, ph)) = resize_geometry::preview_dimensions(edit) {
        ui.weak(format!("{pw} × {ph} px"));
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let confirm = egui::Button::new(label(&state.lang, "picture-resize-confirm").as_ref());
        if ui
            .add_enabled(valid, confirm)
            .on_hover_text(label(&state.lang, "picture-resize-save-hint").as_ref())
            .clicked()
        {
            out.push(Msg::Import(MsgImport::ResizeConfirm));
        }
        let cancel_resp = ui
            .button(label(&state.lang, "common-cancel").as_ref())
            .on_hover_text(label(&state.lang, "picture-resize-cancel-hint").as_ref());
        let cancel_key = egui::Id::unique("studyfrog-resize-cancel-id");
        ui.ctx()
            .data_mut(|d| d.insert_temp(cancel_key, cancel_resp.id));
        if cancel_resp.clicked() {
            out.push(Msg::Import(MsgImport::ResizeCancel));
        }
    });
}
