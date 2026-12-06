//! PDF content stream generator converting layout primitives to graphic operators.

use super::palette::{COLOR_BG_CODE, COLOR_BORDER_SUBTLE, COLOR_MUTED, COLOR_RULE, rgb_to_floats};
use super::primitives::{
    LayoutCodeBlock, LayoutImage, LayoutItem, LayoutPage, LayoutTable, LayoutTaskCheckbox,
};
use super::stream_ops::{emit_text_line, push_line_stroke, push_rect_fill, push_rect_stroke};
use super::to_unicode::{bytes_to_pdf_hex, encode_text_winansi};

/// Draw a code box: its background, its border and its lines of text.
fn emit_code_box(s: &mut String, cb: &LayoutCodeBlock, page_h: f32) {
    let y_pdf = page_h - (cb.y + cb.height);
    push_rect_fill(s, cb.x, y_pdf, cb.width, cb.height, COLOR_BG_CODE);
    push_rect_stroke(
        s,
        cb.x,
        y_pdf,
        cb.width,
        cb.height,
        COLOR_BORDER_SUBTLE,
        0.5,
    );
    for line in &cb.lines {
        emit_text_line(s, line, page_h);
    }
}

/// Draw a table: each cell's background, border and text.
fn emit_table(s: &mut String, tbl: &LayoutTable, page_h: f32) {
    for cell in &tbl.cells {
        let y_pdf = page_h - (cell.y + cell.height);
        if let Some(bg) = cell.bg_color {
            push_rect_fill(s, cell.x, y_pdf, cell.width, cell.height, bg);
        }
        push_rect_stroke(
            s,
            cell.x,
            y_pdf,
            cell.width,
            cell.height,
            COLOR_BORDER_SUBTLE,
            0.5,
        );
        for line in &cell.lines {
            emit_text_line(s, line, page_h);
        }
    }
}

/// Draw a task checkbox, with a tick when it is checked.
fn emit_task_checkbox(s: &mut String, tc: &LayoutTaskCheckbox, page_h: f32) {
    let y_pdf = page_h - (tc.y + tc.size);
    push_rect_stroke(s, tc.x, y_pdf, tc.size, tc.size, [70, 75, 80], 0.7);
    if tc.checked {
        let x = tc.x;
        let y = y_pdf;
        let sz = tc.size;
        push_line_stroke(
            s,
            x + sz * 0.2,
            y + sz * 0.5,
            x + sz * 0.45,
            y + sz * 0.2,
            [30, 132, 73],
            1.2,
        );
        push_line_stroke(
            s,
            x + sz * 0.45,
            y + sz * 0.2,
            x + sz * 0.85,
            y + sz * 0.8,
            [30, 132, 73],
            1.2,
        );
    }
}

/// Draw the placeholder box of a picture, labelled with its alt text or path.
fn emit_image(s: &mut String, img: &LayoutImage, page_h: f32) {
    let y_pdf = page_h - (img.y + img.height);
    push_rect_fill(s, img.x, y_pdf, img.width, img.height, COLOR_BG_CODE);
    push_rect_stroke(
        s,
        img.x,
        y_pdf,
        img.width,
        img.height,
        COLOR_BORDER_SUBTLE,
        0.5,
    );
    let label = if img.alt.is_empty() {
        format!("[Picture: {}]", img.path)
    } else {
        format!("[Picture: {}]", img.alt)
    };
    let encoded = encode_text_winansi(&label);
    let hex = bytes_to_pdf_hex(&encoded);
    let text_y = y_pdf + (img.height / 2.0) - 4.0;
    let (r, g, b) = rgb_to_floats(COLOR_MUTED);
    s.push_str(&format!(
        "BT /F1 9.00 Tf {r:.3} {g:.3} {b:.3} rg 1 0 0 1 {x:.2} {text_y:.2} Tm {hex} Tj ET\n",
        x = img.x + 10.0
    ));
}

/// Generate the full PDF content stream for a page's layout items.
pub fn build_page_content_stream(page: &LayoutPage) -> Vec<u8> {
    let mut s = String::new();
    let page_h = page.height;

    for item in &page.items {
        match item {
            LayoutItem::Text(line) => emit_text_line(&mut s, line, page_h),
            LayoutItem::Heading(h) => emit_text_line(&mut s, &h.line, page_h),
            LayoutItem::Rule(r) => {
                let y_pdf = page_h - r.y;
                push_line_stroke(
                    &mut s,
                    r.x,
                    y_pdf,
                    r.x + r.width,
                    y_pdf,
                    COLOR_RULE,
                    r.thickness,
                );
            }
            LayoutItem::QuoteBar(qb) => {
                let y_bottom = page_h - (qb.y + qb.height);
                let y_top = page_h - qb.y;
                push_line_stroke(&mut s, qb.x, y_bottom, qb.x, y_top, qb.color, qb.width);
            }
            LayoutItem::CodeBox(cb) => emit_code_box(&mut s, cb, page_h),
            LayoutItem::Table(tbl) => emit_table(&mut s, tbl, page_h),
            LayoutItem::TaskCheckbox(tc) => emit_task_checkbox(&mut s, tc, page_h),
            LayoutItem::Image(img) => emit_image(&mut s, img, page_h),
        }
    }

    s.into_bytes()
}
