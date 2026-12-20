//! Drawing a picture of a Markdown text.

use std::cell::RefCell;
use std::rc::Rc;

use eframe::egui::{self, Id, SizeHint, TextureOptions, load::TexturePoll};
use studyfrog_i18n::{Catalogue, t_args};

use crate::images::image_uri;
use crate::model::ui_language::LangState;

thread_local! {
    /// The catalogue of the frame being drawn, for the placeholder texts; `None` until one is built.
    static CATALOGUE: RefCell<Option<Rc<Catalogue>>> = const { RefCell::new(None) };
}

/// Returns the id under which the vault root is remembered in the UI memory.
fn root_key() -> Id {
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
fn placeholder(key: &str, pairs: &[(&str, &str)]) -> String {
    let catalogue = CATALOGUE.with(|c| c.borrow().clone());
    match catalogue {
        Some(catalogue) => t_args(&catalogue, key, pairs),
        None => key.to_owned(),
    }
}

/// The picture at `path` (relative to the vault), or its description when it cannot be shown. egui's
/// own image widget prints a warning sign when loading fails, and the bundled fonts have no glyph for
/// it, so the loading is handled here.
pub fn draw_image(ui: &mut egui::Ui, alt: &str, path: &str) {
    let root = ui.ctx().data(|d| d.get_temp::<String>(root_key()));
    let name = if alt.is_empty() { path } else { alt };
    let Some(uri) = root.as_deref().and_then(|r| image_uri(r, path)) else {
        ui.weak(placeholder("picture-named", &[("name", name)]))
            .on_hover_text(placeholder("picture-outside-hint", &[]));
        return;
    };
    match ui
        .ctx()
        .try_load_texture(&uri, TextureOptions::default(), SizeHint::default())
    {
        Ok(TexturePoll::Ready { texture }) => {
            let image = egui::Image::from_texture(texture)
                .max_width(ui.available_width())
                .alt_text(alt.to_owned());
            ui.add(image);
        }
        Ok(TexturePoll::Pending { .. }) => {
            ui.ctx().request_repaint();
            ui.weak(placeholder("picture-loading", &[("name", name)]));
        }
        Err(_) => {
            ui.weak(placeholder("picture-failed", &[("name", name)]));
        }
    }
}

/// The texture of the vault picture at `path`: `Ok(None)` while it loads, `Err` with what to say when it
/// cannot be shown.
pub fn vault_texture(
    ui: &egui::Ui,
    path: &str,
) -> Result<Option<egui::load::SizedTexture>, String> {
    let root = ui.ctx().data(|d| d.get_temp::<String>(root_key()));
    let uri = root
        .as_deref()
        .and_then(|r| image_uri(r, path))
        .ok_or_else(|| placeholder("picture-outside-text", &[("path", path)]))?;
    match ui
        .ctx()
        .try_load_texture(&uri, TextureOptions::default(), SizeHint::default())
    {
        Ok(TexturePoll::Ready { texture }) => Ok(Some(texture)),
        Ok(TexturePoll::Pending { .. }) => {
            ui.ctx().request_repaint();
            Ok(None)
        }
        Err(_) => Err(placeholder("picture-failed", &[("name", path)])),
    }
}
