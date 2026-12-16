//! What is drawn over a page picture: search hits, selected words, highlights, notes and links.
//! Each kind of paint is in its own submodule; this module re-exports them and holds the shared
//! rectangle helper and the crop highlight.

use eframe::egui::{self, Rect, Vec2};
use studyfrog_pdf::links::PageLink;

mod links;
mod marks;
mod strokes;
mod words;

pub use links::{click_link, paint_links};
pub use marks::paint_marks;
pub use strokes::paint_ink;
pub use words::paint_words;

/// The screen rectangle of a link, given the screen rectangle of the page and the zoom.
fn rect_of(link: &PageLink, page: Rect, logical: f32) -> Rect {
    Rect::from_min_size(
        page.min + Vec2::new(link.x, link.y) * logical,
        Vec2::new(link.width, link.height) * logical,
    )
}

/// Paint a pulsing coordinate highlight overlay over a crop region.
pub fn paint_crop_highlight(
    ui: &egui::Ui,
    anchor: &studyfrog_pdf::crop::PdfCropAnchor,
    page_bounds: (f32, f32),
    page_rect: Rect,
    logical: f32,
    (flash_start, now): (f64, f64),
) {
    super::pdf_highlight::paint_crop_highlight(
        ui,
        anchor,
        page_bounds,
        page_rect,
        logical,
        (flash_start, now),
    );
}
