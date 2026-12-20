//! Drawing a picture of a Markdown text.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use eframe::egui::{self, Id, load::SizedTexture};
use studyfrog_i18n::{Catalogue, t_args};

use studyfrog_service::image_edit::{EditOp, Turn};

use crate::images::image_uri;
use crate::model::ui_language::LangState;
use crate::msg::{Msg, MsgImport};
use crate::picture_budget::texture_bytes;
use crate::picture_card;
use crate::picture_load::{self, Picture};

thread_local! {
    /// The catalogue of the frame being drawn, for the placeholder texts; `None` until one is built.
    static CATALOGUE: RefCell<Option<Rc<Catalogue>>> = const { RefCell::new(None) };
}

/// Returns the id under which the vault root is remembered in the UI memory.
pub(crate) fn root_key() -> Id {
    Id::NULL.with("studyfrog-vault-root")
}

/// Tell the picture drawing where the open vault is (once per frame).
pub fn set_vault_root(ctx: &egui::Context, root: Option<&str>) {
    ctx.data_mut(|d| match root {
        Some(r) => {
            d.insert_temp(root_key(), r.to_owned());
        }
        None => d.remove::<String>(root_key()),
    });
}

/// Tell the picture drawing which catalogue the frame uses for its placeholder texts (once per frame).
pub fn set_catalogue(lang: &LangState) {
    let built = lang.catalogue.as_ref().map(|b| b.0.clone());
    CATALOGUE.with(|c| *c.borrow_mut() = built);
}

/// The placeholder text `key` with its named arguments, from the catalogue of the frame; the key itself
/// before a catalogue is built.
pub fn placeholder(key: &str, pairs: &[(&str, &str)]) -> String {
    let catalogue = CATALOGUE.with(|c| c.borrow().clone());
    match catalogue {
        Some(catalogue) => t_args(&catalogue, key, pairs),
        None => key.to_owned(),
    }
}

/// The picture at `file` under `uri` as the card shows it: a texture that is ready and fits the budget of the
/// card being drawn (DEC-0102). A ready picture past that budget is a failure; loading and failure pass through.
fn picture_in_card(ui: &egui::Ui, uri: &str, file: &Path) -> Picture {
    match picture_load::load(ui.ctx(), uri, file) {
        Picture::Ready(texture) => {
            let [w, h] = texture.size();
            if picture_card::admit(ui.ctx(), uri, texture_bytes(w, h)) {
                Picture::Ready(texture)
            } else {
                Picture::Failed
            }
        }
        other => other,
    }
}

/// The vault root and the picture's address under it, when the picture may be shown at all.
pub(crate) fn root_and_uri(root: Option<&str>, path: &str) -> Option<(String, String)> {
    let root = root?;
    let uri = image_uri(root, path)?;
    Some((root.to_owned(), uri))
}

/// The picture at `path` (relative to the vault), or its description when it cannot be shown. egui's
/// own image widget prints a warning sign when loading fails, and the bundled fonts have no glyph for
/// it, so the loading is handled here.
///
/// The response is returned so that the caller can attach a menu; a shown picture senses clicks for that.
pub fn draw_image(ui: &mut egui::Ui, alt: &str, path: &str) -> egui::Response {
    let root = ui.ctx().data(|d| d.get_temp::<String>(root_key()));
    let name = if alt.is_empty() { path } else { alt };
    let Some((root, uri)) = root_and_uri(root.as_deref(), path) else {
        return ui
            .weak(placeholder("picture-named", &[("name", name)]))
            .on_hover_text(placeholder("picture-outside-hint", &[]));
    };
    match picture_in_card(ui, &uri, &Path::new(&root).join(path)) {
        Picture::Ready(texture) => {
            let image = egui::Image::from_texture(SizedTexture::from_handle(&texture))
                .max_width(ui.available_width())
                .alt_text(alt.to_owned())
                .sense(egui::Sense::click());
            ui.add(image)
        }
        Picture::Loading => ui.weak(placeholder("picture-loading", &[("name", name)])),
        Picture::Failed => ui.weak(placeholder("picture-failed", &[("name", name)])),
    }
}

/// The right-click menu of a vault picture: each turn queues a turned copy of it (EPIC-094 slice 1), and
/// crop starts the crop mode on it (slice 2).
pub fn picture_menu(ui: &mut egui::Ui, path: &str, out: &mut Vec<Msg>) {
    for (turn, key) in [
        (Turn::Right, "picture-rotate-right"),
        (Turn::Left, "picture-rotate-left"),
    ] {
        let hint = placeholder(&format!("{key}-hint"), &[]);
        if ui.button(placeholder(key, &[])).on_hover_text(hint).clicked() {
            out.push(Msg::Import(MsgImport::EditPicture(
                path.to_owned(),
                EditOp::Rotate(turn),
            )));
            ui.close();
        }
    }
    let hint = placeholder("picture-crop-hint", &[]);
    if ui.button(placeholder("picture-crop", &[])).on_hover_text(hint).clicked() {
        out.push(Msg::Import(MsgImport::CropStart(path.to_owned())));
        ui.close();
    }
}

/// The texture of the vault picture at `path`, for a picture drawn inside a larger view; `Err` with what
/// to say when it cannot be shown.
pub fn vault_texture(ui: &egui::Ui, path: &str) -> Result<SizedTexture, String> {
    let root = ui.ctx().data(|d| d.get_temp::<String>(root_key()));
    let (root, uri) = root_and_uri(root.as_deref(), path)
        .ok_or_else(|| placeholder("picture-outside-text", &[("path", path)]))?;
    match picture_in_card(ui, &uri, &Path::new(&root).join(path)) {
        Picture::Ready(texture) => Ok(SizedTexture::from_handle(&texture)),
        Picture::Loading => Err(placeholder("picture-loading", &[("name", path)])),
        Picture::Failed => Err(placeholder("picture-failed", &[("name", path)])),
    }
}
