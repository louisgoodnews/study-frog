//! The crop mode on a shown picture (EPIC-094 slice 2): drag or arrow keys adjust the rectangle,
//! and Enter/Escape or confirm/cancel buttons finish or discard it.

use eframe::egui::{self, Id, Key, Pos2, Rect, Sense, vec2};

use crate::crop_geometry::{self, CropEdit};
use crate::msg::{Msg, MsgImport};
use crate::view::image::{self, placeholder};

/// The id under which the crop being made is kept in the frame memory, for the picture drawing.
fn crop_key() -> Id {
    Id::NULL.with("studyfrog-crop-edit")
}

/// Tell the picture drawing which crop is being made (once per frame): the crop mode draws on the picture
/// it is for.
pub fn set_crop(ctx: &egui::Context, edit: Option<&CropEdit>) {
    ctx.data_mut(|d| match edit {
        Some(e) => _ = d.insert_temp(crop_key(), e.clone()),
        None => d.remove::<CropEdit>(crop_key()),
    });
}

/// The crop mode of the shown picture at `path`, when that picture is the one being cropped.
pub fn crop_on(ui: &mut egui::Ui, path: &str, shown: &egui::Response, out: &mut Vec<Msg>) {
    let Some(edit) = ui.ctx().data(|d| d.get_temp::<CropEdit>(crop_key())) else {
        return;
    };
    if edit.path != path {
        return;
    }
    let Some(pixels) = image::picture_pixels(ui, path) else {
        if !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(Key::Escape)) {
            out.push(Msg::Import(MsgImport::CropCancel));
        }
        return;
    };
    handle_keys(ui, pixels, &edit, out);
    drag_area(ui, shown.rect, pixels, &edit, out);
    buttons(ui, shown.rect, &edit, out);
}

/// Handles Arrow nudge (`Shift+Arrow` resize), `Enter` confirm, `Escape` cancel, and `[`/`]` rotate.
fn handle_keys(ui: &egui::Ui, pixels: [u32; 2], edit: &CropEdit, out: &mut Vec<Msg>) {
    if ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        out.push(Msg::Import(MsgImport::CropCancel));
        return;
    }
    if edit.rect.is_some() && ui.input(|i| i.key_pressed(Key::Enter)) {
        out.push(Msg::Import(MsgImport::CropConfirm));
        return;
    }
    if image::rotate_keys(ui, &edit.path, out) {
        return;
    }
    let s = crop_geometry::NUDGE_STEP_PX;
    let (dx, dy, shift) = ui.input(|i| {
        let dx = i32::from(i.key_pressed(Key::ArrowRight)) * s
            - i32::from(i.key_pressed(Key::ArrowLeft)) * s;
        let dy = i32::from(i.key_pressed(Key::ArrowDown)) * s
            - i32::from(i.key_pressed(Key::ArrowUp)) * s;
        (dx, dy, i.modifiers.shift)
    });
    if (dx != 0 || dy != 0)
        && let Some(base) = edit.rect.or_else(|| crop_geometry::default_box(pixels))
    {
        let next = if shift {
            crop_geometry::resize_box(base, dx, dy, pixels)
        } else {
            crop_geometry::nudge_box(base, dx, dy, pixels)
        };
        out.push(Msg::Import(MsgImport::CropSet(Some(next))));
    }
}

/// Makes the shown picture a drag area: the drag start is kept in the frame memory, and each frame of the
/// drag reports the rectangle it makes (`None` while it is too small). The current rectangle is drawn.
pub fn drag_area(
    ui: &mut egui::Ui,
    shown: Rect,
    pixels: [u32; 2],
    edit: &CropEdit,
    out: &mut Vec<Msg>,
) {
    let id = ui.scope_id().with("studyfrog-crop-drag");
    let response = ui.interact(shown, id, Sense::drag());
    if response.drag_started()
        && let Some(start) = response.interact_pointer_pos()
    {
        ui.data_mut(|d| d.insert_temp::<Pos2>(id, start));
    }
    if response.dragged() {
        let start = ui.data(|d| d.get_temp::<Pos2>(id));
        if let (Some(start), Some(now)) = (start, response.interact_pointer_pos()) {
            out.push(Msg::Import(MsgImport::CropSet(crop_geometry::drag_box(
                start, now, shown, pixels,
            ))));
        }
    }
    if let Some(screen) = edit
        .rect
        .and_then(|r| crop_geometry::box_to_screen(r, shown, pixels))
    {
        ui.painter().rect_stroke(
            screen,
            0.0,
            ui.visuals().selection.stroke,
            egui::StrokeKind::Outside,
        );
    }
}

/// The hint, and the confirm and cancel buttons, placed under the picture. Confirm is off until a drag
/// or arrow key has given a rectangle.
pub fn buttons(ui: &mut egui::Ui, shown: Rect, edit: &CropEdit, out: &mut Vec<Msg>) {
    let origin = shown.left_bottom() + vec2(0.0, 4.0);
    egui::Area::new(Id::unique("studyfrog-crop-bar"))
        .order(egui::Order::Foreground)
        .fixed_pos(origin)
        .show(ui.ctx(), |ui| {
            ui.weak(placeholder("picture-crop-hint", &[]));
            ui.horizontal(|ui| {
                let confirm = egui::Button::new(placeholder("picture-crop-confirm", &[]));
                let hint = placeholder("picture-crop-confirm-hint", &[]);
                if ui
                    .add_enabled(edit.rect.is_some(), confirm)
                    .on_hover_text(hint)
                    .clicked()
                {
                    out.push(Msg::Import(MsgImport::CropConfirm));
                }
                let hint = placeholder("picture-crop-cancel-hint", &[]);
                if ui
                    .button(placeholder("picture-crop-cancel", &[]))
                    .on_hover_text(hint)
                    .clicked()
                {
                    out.push(Msg::Import(MsgImport::CropCancel));
                }
            });
        });
}
