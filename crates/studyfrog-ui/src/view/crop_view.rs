//! The crop mode on a shown picture (EPIC-094 slice 2): a drag over the picture draws the rectangle and
//! reports it, and the confirm and cancel buttons under it send the crop as a picture edit does. The
//! geometry is in `crop_geometry`; this file only draws and reads the pointer.

use std::path::Path;

use eframe::egui::{self, Id, Pos2, Rect, Sense, vec2};
use studyfrog_service::image_edit::CropBox;

use crate::crop_geometry::{self, CropEdit};
use crate::msg::{Msg, MsgImport};
use crate::picture_load::{self, Picture};
use crate::view::image::{self, placeholder};

/// The id under which the crop being made is kept in the frame memory, for the picture drawing.
fn crop_key() -> Id {
    Id::NULL.with("studyfrog-crop-edit")
}

/// Tell the picture drawing which crop is being made (once per frame): the crop mode draws on the picture
/// it is for.
pub fn set_crop(ctx: &egui::Context, edit: Option<&CropEdit>) {
    ctx.data_mut(|d| match edit {
        Some(e) => {
            d.insert_temp(crop_key(), e.clone());
        }
        None => {
            d.remove::<CropEdit>(crop_key());
        }
    });
}

/// The crop mode of the shown picture at `path`, when that picture is the one being cropped and its
/// pixels are known. `shown` is the picture's response, so its rectangle is the picture on screen.
pub fn crop_on(ui: &mut egui::Ui, path: &str, shown: &egui::Response, out: &mut Vec<Msg>) {
    let Some(edit) = ui.ctx().data(|d| d.get_temp::<CropEdit>(crop_key())) else {
        return;
    };
    if edit.path != path {
        return;
    }
    let Some(pixels) = picture_pixels(ui, path) else {
        return;
    };
    drag_area(ui, shown.rect, pixels, &edit, out);
    buttons(ui, shown.rect, &edit, out);
}

/// The size in pixels of the vault picture at `path`, when it is decoded and shown.
fn picture_pixels(ui: &egui::Ui, path: &str) -> Option<[u32; 2]> {
    let root = ui.ctx().data(|d| d.get_temp::<String>(image::root_key()))?;
    let (root, uri) = image::root_and_uri(Some(root.as_str()), path)?;
    match picture_load::load(ui.ctx(), &uri, &Path::new(&root).join(path)) {
        Picture::Ready(texture) => {
            let [w, h] = texture.size();
            Some([u32::try_from(w).ok()?, u32::try_from(h).ok()?])
        }
        Picture::Loading | Picture::Failed => None,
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
            let rect = crop_geometry::drag_box(start, now, shown, pixels);
            out.push(Msg::Import(MsgImport::CropSet(rect)));
        }
    }
    draw_rect(ui, shown, pixels, edit.rect);
}

/// Outlines the crop rectangle on the picture, when there is one.
fn draw_rect(ui: &egui::Ui, shown: Rect, pixels: [u32; 2], rect: Option<CropBox>) {
    let Some(screen) = rect.and_then(|r| crop_geometry::box_to_screen(r, shown, pixels)) else {
        return;
    };
    let stroke = ui.visuals().selection.stroke;
    ui.painter()
        .rect_stroke(screen, 0.0, stroke, egui::StrokeKind::Outside);
}

/// The hint, and the confirm and cancel buttons, placed under the picture. Confirm is off until a drag
/// has given a rectangle.
pub fn buttons(ui: &egui::Ui, shown: Rect, edit: &CropEdit, out: &mut Vec<Msg>) {
    let origin = shown.left_bottom() + vec2(0.0, 4.0);
    egui::Area::new(Id::unique("studyfrog-crop-bar"))
        .order(egui::Order::Foreground)
        .fixed_pos(origin)
        .show(ui.ctx(), |ui| {
            ui.weak(placeholder("picture-crop-hint", &[]));
            ui.horizontal(|ui| {
                let confirm = egui::Button::new(placeholder("picture-crop-confirm", &[]));
                let hint = placeholder("picture-crop-confirm-hint", &[]);
                if ui.add_enabled(edit.rect.is_some(), confirm).on_hover_text(hint).clicked() {
                    out.push(Msg::Import(MsgImport::CropConfirm));
                }
                let hint = placeholder("picture-crop-cancel-hint", &[]);
                if ui.button(placeholder("picture-crop-cancel", &[])).on_hover_text(hint).clicked() {
                    out.push(Msg::Import(MsgImport::CropCancel));
                }
            });
        });
}
