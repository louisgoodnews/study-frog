//! Page pictures as textures: uploaded on first use and let go when the state drops the picture.
//!
//! A texture is keyed by the pixels it holds, not by the scale that was requested. A low-resolution
//! fallback picture shown while a sharp render is in flight therefore gets its own texture and can
//! never be reused for the high-resolution picture of the same page.

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use studyfrog_pdf::render::Pixels;

use crate::pdf_types::{PageKey, PdfView};

fn texture_id(path: &str, page: usize, px: &Pixels) -> egui::Id {
    egui::Id::NULL.with(("pdf-texture", path, page, px.width, px.height))
}

/// The texture of a picture, uploaded on first use.
pub fn texture(ctx: &egui::Context, path: &str, key: PageKey, px: &Pixels) -> TextureHandle {
    let id = texture_id(path, key.page, px);
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return t;
    }
    let image =
        ColorImage::from_rgba_unmultiplied([px.width as usize, px.height as usize], &px.rgba);
    let handle = ctx.load_texture(
        format!("pdf-{}-{}x{}", key.page, px.width, px.height),
        image,
        TextureOptions::LINEAR,
    );
    let list_id = egui::Id::NULL.with("pdf-texture-list");
    ctx.data_mut(|d| {
        d.insert_temp(id, handle.clone());
        let mut list: Vec<egui::Id> = d.get_temp(list_id).unwrap_or_default();
        list.push(id);
        d.insert_temp(list_id, list);
    });
    handle
}

/// Let go of textures whose picture the state no longer holds.
pub fn prune(ctx: &egui::Context, view: &PdfView) {
    let live: Vec<egui::Id> = view
        .pictures
        .iter()
        .map(|(k, px)| texture_id(&view.path, k.page, px))
        .collect();
    let list_id = egui::Id::NULL.with("pdf-texture-list");
    ctx.data_mut(|d| {
        let list: Vec<egui::Id> = d.get_temp(list_id).unwrap_or_default();
        let (keep, drop): (Vec<_>, Vec<_>) = list.into_iter().partition(|id| live.contains(id));
        drop.iter().for_each(|id| d.remove::<TextureHandle>(*id));
        d.insert_temp(list_id, keep);
    });
}

#[cfg(test)]
mod tests {
    use super::texture_id;
    use studyfrog_pdf::render::Pixels;

    fn px(width: u32, height: u32) -> Pixels {
        Pixels {
            width,
            height,
            rgba: Vec::new(),
        }
    }

    #[test]
    fn fallback_and_sharp_pictures_of_one_page_get_distinct_textures() {
        let thumb = texture_id("a.pdf", 0, &px(250, 330));
        let sharp = texture_id("a.pdf", 0, &px(1250, 1650));
        assert_ne!(thumb, sharp);
    }

    #[test]
    fn same_pixels_map_to_the_same_texture() {
        assert_eq!(
            texture_id("a.pdf", 3, &px(800, 1000)),
            texture_id("a.pdf", 3, &px(800, 1000))
        );
    }
}
