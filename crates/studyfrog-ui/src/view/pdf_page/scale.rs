//! The scale of a page picture: the zoom turned into logical pixels, and the largest scale the
//! renderer and the texture size allow.
use eframe::egui::Vec2;

use crate::pdf_types::{PdfView, Zoom};

/// Logical pixels per point at 100 %.
pub(crate) const POINT_PX: f32 = 96.0 / 72.0;
/// The margin kept free around a page, in logical pixels, so the page does not touch the edges.
const MARGIN: f32 = 24.0;

/// The largest scale (thousandths, a multiple of 50) at which a page of `page` points fits into a
/// texture of `max_side` texels a side and into the renderer's pixel budget. Above it the page
/// is drawn at this scale and stretched, rather than failing to render or to upload.
pub fn max_milli(page: (f32, f32), max_side: usize) -> f32 {
    let (w, h) = (page.0.max(1.0), page.1.max(1.0));
    let by_side = (max_side.saturating_sub(1) as f32) / w.max(h);
    let by_pixels = (studyfrog_pdf::limits::MAX_RENDER_PIXELS as f32 / (w * h)).sqrt();
    ((by_side.min(by_pixels) * 1000.0 / 50.0).floor() * 50.0).max(50.0)
}

/// The scale (thousandths of a pixel per point) and the size on screen in logical pixels.
pub(crate) fn layout(
    view: &PdfView,
    avail: Vec2,
    ppp: f32,
    page: (f32, f32),
    max_side: usize,
) -> (u32, f32) {
    layout_at(view.zoom, avail, ppp, page, max_side)
}

/// As `layout`, for the zoom `zoom`: a touch gesture lays the page out at its new zoom in the
/// frame it happens, so the picture and the scroll offset agree.
pub(crate) fn layout_at(
    zoom: Zoom,
    avail: Vec2,
    ppp: f32,
    page: (f32, f32),
    max_side: usize,
) -> (u32, f32) {
    let wide = (avail.x - MARGIN).max(100.0) / page.0.max(1.0);
    let high = (avail.y - MARGIN).max(100.0) / page.1.max(1.0);
    let logical = match zoom {
        Zoom::FitWidth => wide,
        Zoom::FitPage => wide.min(high),
        Zoom::Percent(p) => p as f32 / 100.0 * POINT_PX,
    };
    // Steps of 0.01 pixels per point: a coarser step (0.05) leaves the picture up to 9 % off the
    // screen at small scales, such as a FitPage page in a short window.
    let milli = ((logical * ppp * 100.0).round() * 10.0).clamp(50.0, 16000.0);
    (milli.min(max_milli(page, max_side)) as u32, logical)
}
