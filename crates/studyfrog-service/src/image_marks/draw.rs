//! Raster primitives for picture marks: pixel alpha blending, thick lines, boxes, and arrows. Pure.

use image::{Rgba, RgbaImage};

/// Blends `color` scaled by `alpha` (`0.0..=1.0`) onto `(x, y)` if inside `img` bounds.
pub(super) fn blend_pixel(img: &mut RgbaImage, x: i32, y: i32, color: Rgba<u8>, alpha: f32) {
    if x < 0 || y < 0 {
        return;
    }
    let (ux, uy) = (x as u32, y as u32);
    if ux >= img.width() || uy >= img.height() {
        return;
    }
    let a = (f32::from(color.0[3]) / 255.0) * alpha.clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    if a >= 0.999 {
        img.put_pixel(ux, uy, color);
        return;
    }
    let dst = img.get_pixel(ux, uy).0;
    let inv = 1.0 - a;
    let blend = |s: u8, d: u8| -> u8 {
        (f32::from(s) * a + f32::from(d) * inv)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    let out_a = (a + (f32::from(dst[3]) / 255.0) * inv) * 255.0;
    img.put_pixel(
        ux,
        uy,
        Rgba([
            blend(color.0[0], dst[0]),
            blend(color.0[1], dst[1]),
            blend(color.0[2], dst[2]),
            out_a.round().clamp(0.0, 255.0) as u8,
        ]),
    );
}

/// Stamps a filled brush of diameter `stroke` centered around `(cx, cy)`.
fn stamp_disc(img: &mut RgbaImage, cx: i32, cy: i32, stroke: u32, color: Rgba<u8>) {
    if stroke <= 1 {
        blend_pixel(img, cx, cy, color, 1.0);
        return;
    }
    if stroke == 2 {
        for dy in 0..=1 {
            for dx in 0..=1 {
                blend_pixel(img, cx + dx, cy + dy, color, 1.0);
            }
        }
        return;
    }
    let r = (stroke as i32) / 2;
    let r2 = f32::from(stroke as i16) * 0.5;
    let lim = r2 * r2;
    for dy in -r..=r {
        for dx in -r..=r {
            if (dx * dx + dy * dy) as f32 <= lim {
                blend_pixel(img, cx + dx, cy + dy, color, 1.0);
            }
        }
    }
}

/// Draws a line segment between `a` and `b` with brush diameter `stroke`.
pub(super) fn draw_line(
    img: &mut RgbaImage,
    a: (i32, i32),
    b: (i32, i32),
    stroke: u32,
    color: Rgba<u8>,
) {
    let (mut x, mut y) = a;
    let (x1, y1) = b;
    let dx = (x1 - x).abs();
    let sx = if x < x1 { 1 } else { -1 };
    let dy = -(y1 - y).abs();
    let sy = if y < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        stamp_disc(img, x, y, stroke, color);
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

/// Draws an axis-aligned rectangle outline between `a` and `b`.
pub(super) fn draw_box(
    img: &mut RgbaImage,
    a: (i32, i32),
    b: (i32, i32),
    stroke: u32,
    color: Rgba<u8>,
) {
    let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
    let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
    draw_line(img, (x0, y0), (x1, y0), stroke, color);
    draw_line(img, (x1, y0), (x1, y1), stroke, color);
    draw_line(img, (x1, y1), (x0, y1), stroke, color);
    draw_line(img, (x0, y1), (x0, y0), stroke, color);
}

/// Draws a shaft from `from` to `to` and two arrowhead wings at `to`.
pub(super) fn draw_arrow(
    img: &mut RgbaImage,
    from: (i32, i32),
    to: (i32, i32),
    stroke: u32,
    color: Rgba<u8>,
) {
    draw_line(img, from, to, stroke, color);
    let dx = (to.0 - from.0) as f32;
    let dy = (to.1 - from.1) as f32;
    let len = dx.hypot(dy);
    if len < 1.0 {
        return;
    }
    let head = (stroke as f32 * 5.0)
        .clamp(8.0, 48.0)
        .min(len * 0.45)
        .max(4.0_f32.min(len));
    let (ux, uy) = (dx / len, dy / len);
    let (cos_a, sin_a) = (0.866_025_4_f32, 0.5_f32);
    let w1 = (
        (to.0 as f32 - head * (ux * cos_a - uy * sin_a)).round() as i32,
        (to.1 as f32 - head * (uy * cos_a + ux * sin_a)).round() as i32,
    );
    let w2 = (
        (to.0 as f32 - head * (ux * cos_a + uy * sin_a)).round() as i32,
        (to.1 as f32 - head * (uy * cos_a - ux * sin_a)).round() as i32,
    );
    draw_line(img, to, w1, stroke, color);
    draw_line(img, to, w2, stroke, color);
}
