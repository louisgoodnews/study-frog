//! Vault picture action menu and keyboard shortcuts (EPIC-094).

use std::path::Path;

use eframe::egui;
use studyfrog_service::image_edit::{EditOp, Turn};

use super::{placeholder, root_and_uri, root_key};
use crate::msg::{Msg, MsgImport};
use crate::picture_load::{self, Picture};

/// Returns the `[width, height]` pixel dimensions of the vault picture at `path` when loaded.
pub fn picture_pixels(ui: &egui::Ui, path: &str) -> Option<[u32; 2]> {
    let root = ui.ctx().data(|d| d.get_temp::<String>(root_key()))?;
    let (root, uri) = root_and_uri(Some(root.as_str()), path)?;
    match picture_load::load(ui.ctx(), &uri, &Path::new(&root).join(path)) {
        Picture::Ready(texture) => {
            let [w, h] = texture.size();
            Some([u32::try_from(w).ok()?, u32::try_from(h).ok()?])
        }
        Picture::Loading | Picture::Failed => None,
    }
}

/// Handles `[` (rotate left) and `]` (rotate right) keyboard shortcuts for `path`, returning `true` if handled.
pub fn rotate_keys(ui: &egui::Ui, path: &str, out: &mut Vec<Msg>) -> bool {
    if ui.ctx().egui_wants_keyboard_input() {
        return false;
    }
    let left = ui.input(|i| i.key_pressed(egui::Key::OpenBracket));
    let right = ui.input(|i| i.key_pressed(egui::Key::CloseBracket));
    if left {
        out.push(Msg::Import(MsgImport::EditPicture(
            path.to_owned(),
            EditOp::Rotate(Turn::Left),
        )));
    }
    if right {
        out.push(Msg::Import(MsgImport::EditPicture(
            path.to_owned(),
            EditOp::Rotate(Turn::Right),
        )));
    }
    left || right
}

/// The picture actions menu: rotate right/left, crop, resize, and annotate.
pub fn picture_menu(ui: &mut egui::Ui, path: &str, out: &mut Vec<Msg>) {
    if rotate_keys(ui, path, out) {
        ui.close();
        return;
    }
    for (turn, key) in [
        (Turn::Right, "picture-rotate-right"),
        (Turn::Left, "picture-rotate-left"),
    ] {
        let hint = placeholder(&format!("{key}-hint"), &[]);
        if ui
            .button(placeholder(key, &[]))
            .on_hover_text(hint)
            .clicked()
        {
            out.push(Msg::Import(MsgImport::EditPicture(
                path.to_owned(),
                EditOp::Rotate(turn),
            )));
            ui.close();
        }
    }
    let crop_hint = placeholder("picture-crop-hint", &[]);
    if ui
        .button(placeholder("picture-crop", &[]))
        .on_hover_text(crop_hint)
        .clicked()
    {
        out.push(Msg::Import(MsgImport::CropStart(path.to_owned())));
        ui.close();
    }
    let resize_hint = placeholder("picture-resize-hint", &[]);
    if ui
        .button(placeholder("picture-resize", &[]))
        .on_hover_text(resize_hint)
        .clicked()
    {
        let size = picture_pixels(ui, path);
        out.push(Msg::Import(MsgImport::ResizeStart(path.to_owned(), size)));
        ui.close();
    }
    let ann_hint = placeholder("picture-annotate-hint", &[]);
    if ui
        .button(placeholder("picture-annotate", &[]))
        .on_hover_text(ann_hint)
        .clicked()
    {
        out.push(Msg::Import(MsgImport::AnnotateStart(path.to_owned())));
        ui.close();
    }
}
