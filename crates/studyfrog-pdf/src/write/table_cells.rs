//! Cell placement for one table row: column widths, alignment and the cells' text.

use studyfrog_md::blocks::{Align, Row, Span};

use super::palette::Rgb;
use super::primitives::{LayoutTableCell, TextLine};
use super::wrap::wrap_spans;

/// Horizontal padding inside a table cell in points.
const CELL_PAD_X: f32 = 6.0;
/// Vertical padding inside a table cell in points.
const CELL_PAD_Y: f32 = 4.0;
/// Font size of table text in points.
const TABLE_FONT_SIZE: f32 = 8.5;
/// Height of one table text line in points.
const TABLE_LINE_HEIGHT: f32 = 11.0;

/// Equal column widths that share `total_w` between `num_cols` columns.
pub(super) fn calculate_col_widths(num_cols: usize, total_w: f32) -> Vec<f32> {
    if num_cols == 0 {
        return Vec::new();
    }
    let col_w = total_w / num_cols as f32;
    vec![col_w; num_cols]
}

/// Move a text line horizontally to its alignment inside a cell.
fn align_line_x(x: f32, inner_w: f32, align: Align, line: &mut TextLine) {
    let line_w: f32 = line.runs.iter().map(|r| r.width).sum();
    let offset = match align {
        Align::Center => (inner_w - line_w).max(0.0) / 2.0,
        Align::Right => (inner_w - line_w).max(0.0),
        Align::Left | Align::None => 0.0,
    };
    line.x = x + offset;
}

/// Place the cells of one row at height `y`; returns the cells and the row height.
#[allow(clippy::too_many_arguments)]
pub(super) fn layout_row_cells(
    row: &Row,
    aligns: &[Align],
    col_widths: &[f32],
    start_x: f32,
    y: f32,
    is_header: bool,
    bg_color: Option<Rgb>,
) -> (Vec<LayoutTableCell>, f32) {
    let mut cells = Vec::new();
    let mut cell_lines_list = Vec::new();
    let mut max_lines = 1;

    for (c, col_w) in col_widths.iter().enumerate() {
        let inner_w = (col_w - CELL_PAD_X * 2.0).max(10.0);
        let cell_spans: &[Span] = row.get(c).map(|v| v.as_slice()).unwrap_or(&[]);
        let mut spans_with_bold = cell_spans.to_vec();
        if is_header {
            for s in &mut spans_with_bold {
                s.style.bold = true;
            }
        }
        let lines = wrap_spans(
            &spans_with_bold,
            inner_w,
            TABLE_FONT_SIZE,
            TABLE_LINE_HEIGHT,
        );
        max_lines = max_lines.max(lines.len().max(1));
        cell_lines_list.push(lines);
    }

    let row_h = max_lines as f32 * TABLE_LINE_HEIGHT + CELL_PAD_Y * 2.0;
    let mut cur_x = start_x;

    for (c, col_w) in col_widths.iter().enumerate() {
        let inner_w = (col_w - CELL_PAD_X * 2.0).max(10.0);
        let align = aligns.get(c).copied().unwrap_or(Align::Left);
        let mut positioned_lines = cell_lines_list[c].clone();
        let mut line_y = y + CELL_PAD_Y;
        for line in &mut positioned_lines {
            line.y = line_y;
            align_line_x(cur_x + CELL_PAD_X, inner_w, align, line);
            line_y += TABLE_LINE_HEIGHT;
        }

        cells.push(LayoutTableCell {
            x: cur_x,
            y,
            width: *col_w,
            height: row_h,
            lines: positioned_lines,
            is_header,
            bg_color,
        });
        cur_x += *col_w;
    }

    (cells, row_h)
}
