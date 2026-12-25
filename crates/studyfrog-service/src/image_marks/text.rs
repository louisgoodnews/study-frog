//! Text label rendering for picture marks using `ttf-parser` and the bundled Noto Sans font. Pure.

use image::{Rgba, RgbaImage};
use ttf_parser::Face;

use super::outline::PathFlattener;
use super::raster::fill_edges;

/// Noto Sans Regular bundled in `assets/fonts/` (SIL OFL 1.1).
const NOTO_SANS: &[u8] = include_bytes!("../../../../assets/fonts/NotoSans-Regular.ttf");

/// Draws `text` onto `img` with its top-left corner at `(x, y)` in `color`.
/// Empty strings and glyphs missing from the bundled font are skipped without panicking.
pub(super) fn draw_text(img: &mut RgbaImage, x: i32, y: i32, text: &str, color: Rgba<u8>) {
    if text.is_empty() {
        return;
    }
    let Ok(face) = Face::parse(NOTO_SANS, 0) else {
        return;
    };
    let px_size = (img.height() / 30).max(12) as f32;
    let scale = px_size / f32::from(face.units_per_em()).max(1.0);
    let ascender = f32::from(face.ascender()) * scale;
    let line_h = ((f32::from(face.ascender()) - f32::from(face.descender())
        + f32::from(face.line_gap()))
        * scale)
        .max(px_size);
    let mut cx = x as f32;
    let mut cy = y as f32 + ascender;
    for ch in text.chars() {
        if ch == '\n' {
            cx = x as f32;
            cy += line_h;
            continue;
        }
        if ch.is_control() {
            continue;
        }
        let Some(gid) = face.glyph_index(ch) else {
            continue;
        };
        let mut builder = PathFlattener {
            edges: Vec::new(),
            start: (0.0, 0.0),
            cur: (0.0, 0.0),
            scale,
            ox: cx,
            oy: cy,
        };
        face.outline_glyph(gid, &mut builder);
        fill_edges(img, &builder.edges, color);
        let adv = face.glyph_hor_advance(gid).map(f32::from).unwrap_or(0.0) * scale;
        cx += adv;
    }
}
