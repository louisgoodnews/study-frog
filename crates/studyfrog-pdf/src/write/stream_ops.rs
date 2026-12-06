//! Content-stream operators for rectangles, lines and text runs.

use super::palette::{COLOR_BG_INLINE_CODE, Rgb, rgb_to_floats};
use super::pdf_fonts::select_font;
use super::primitives::TextLine;
use super::to_unicode::{bytes_to_pdf_hex, encode_text_winansi};

/// Fill a rectangle with a colour; `y_pdf` is measured from the bottom of the page.
pub(super) fn push_rect_fill(s: &mut String, x: f32, y_pdf: f32, w: f32, h: f32, color: Rgb) {
    let (r, g, b) = rgb_to_floats(color);
    s.push_str(&format!(
        "q {r:.3} {g:.3} {b:.3} rg {x:.2} {y_pdf:.2} {w:.2} {h:.2} re f Q\n"
    ));
}

/// Stroke the outline of a rectangle with a line of width `lw`.
#[allow(clippy::too_many_arguments)]
pub(super) fn push_rect_stroke(
    s: &mut String,
    x: f32,
    y_pdf: f32,
    w: f32,
    h: f32,
    color: Rgb,
    lw: f32,
) {
    let (r, g, b) = rgb_to_floats(color);
    s.push_str(&format!(
        "q {lw:.2} w {r:.3} {g:.3} {b:.3} RG {x:.2} {y_pdf:.2} {w:.2} {h:.2} re S Q\n"
    ));
}

/// Stroke a straight line from one point to another.
#[allow(clippy::too_many_arguments)]
pub(super) fn push_line_stroke(
    s: &mut String,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    color: Rgb,
    lw: f32,
) {
    let (r, g, b) = rgb_to_floats(color);
    s.push_str(&format!(
        "q {lw:.2} w {r:.3} {g:.3} {b:.3} RG {x1:.2} {y1:.2} m {x2:.2} {y2:.2} l S Q\n"
    ));
}

/// Write one line of text, with the background of its code runs and their underlines and strike-throughs.
pub(super) fn emit_text_line(s: &mut String, line: &TextLine, page_h: f32) {
    let mut cur_x = line.x;
    let y_base = page_h - (line.y + line.baseline);

    for run in &line.runs {
        let (r, g, b) = rgb_to_floats(run.color);
        let font_tag = select_font(run.bold, run.italic, run.code);

        if run.code {
            let pill_y = page_h - (line.y + line.height);
            push_rect_fill(
                s,
                cur_x - 1.0,
                pill_y,
                run.width + 2.0,
                line.height,
                COLOR_BG_INLINE_CODE,
            );
        }

        let encoded = encode_text_winansi(&run.text);
        let hex_str = bytes_to_pdf_hex(&encoded);
        s.push_str(&format!(
            "BT /{font_tag} {sz:.2} Tf {r:.3} {g:.3} {b:.3} rg 1 0 0 1 {cur_x:.2} {y_base:.2} Tm {hex_str} Tj ET\n",
            sz = run.font_size
        ));

        if run.underline {
            let uy = y_base - 1.5;
            push_line_stroke(s, cur_x, uy, cur_x + run.width, uy, run.color, 0.6);
        }
        if run.strike {
            let sy = y_base + run.font_size * 0.3;
            push_line_stroke(s, cur_x, sy, cur_x + run.width, sy, run.color, 0.6);
        }
        cur_x += run.width;
    }
}
