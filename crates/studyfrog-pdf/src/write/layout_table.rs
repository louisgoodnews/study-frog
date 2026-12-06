//! Layout and pagination for tables with zebra striping and header repetition.

use studyfrog_md::blocks::{Align, Row};

use super::palette::{COLOR_BG_CODE, COLOR_BG_TABLE_HEADER};
use super::primitives::{LayoutItem, LayoutPage, LayoutTable};
use super::table_cells::{calculate_col_widths, layout_row_cells};

/// Layout a table onto pages, cleanly splitting across page boundaries with repeated header.
#[allow(clippy::too_many_arguments)]
pub fn layout_table_block(
    aligns: &[Align],
    header: &Row,
    rows: &[Row],
    page: &mut LayoutPage,
    pages: &mut Vec<LayoutPage>,
    cursor_y: &mut f32,
    (content_x, content_top, content_w, content_h): (f32, f32, f32, f32),
) {
    let num_cols = aligns
        .len()
        .max(header.len())
        .max(rows.iter().map(|r| r.len()).max().unwrap_or(0));
    if num_cols == 0 {
        return;
    }
    let col_widths = calculate_col_widths(num_cols, content_w);

    let (_hdr_cells, hdr_h) = layout_row_cells(
        header,
        aligns,
        &col_widths,
        content_x,
        *cursor_y,
        true,
        Some(COLOR_BG_TABLE_HEADER),
    );

    let mut current_table_cells = Vec::new();
    let mut table_start_y = *cursor_y;

    if content_h - *cursor_y < hdr_h + 20.0 {
        pages.push(std::mem::replace(
            page,
            super::primitives::new_layout_page(pages.len() + 1, page.width, page.height),
        ));
        *cursor_y = content_top;
        table_start_y = content_top;
    }

    let (hdr_cells, hdr_h) = layout_row_cells(
        header,
        aligns,
        &col_widths,
        content_x,
        *cursor_y,
        true,
        Some(COLOR_BG_TABLE_HEADER),
    );
    current_table_cells.extend(hdr_cells);
    *cursor_y += hdr_h;

    for (row_idx, row) in rows.iter().enumerate() {
        let bg = if row_idx % 2 == 1 {
            Some(COLOR_BG_CODE)
        } else {
            None
        };
        let (_temp_cells, row_h) =
            layout_row_cells(row, aligns, &col_widths, content_x, *cursor_y, false, bg);

        if *cursor_y + row_h > content_h {
            if !current_table_cells.is_empty() {
                page.items.push(LayoutItem::Table(LayoutTable {
                    x: content_x,
                    y: table_start_y,
                    width: content_w,
                    height: *cursor_y - table_start_y,
                    cells: std::mem::take(&mut current_table_cells),
                }));
            }
            pages.push(std::mem::replace(
                page,
                super::primitives::new_layout_page(pages.len() + 1, page.width, page.height),
            ));
            *cursor_y = content_top;
            table_start_y = content_top;

            let (rep_hdr, rh_h) = layout_row_cells(
                header,
                aligns,
                &col_widths,
                content_x,
                *cursor_y,
                true,
                Some(COLOR_BG_TABLE_HEADER),
            );
            current_table_cells.extend(rep_hdr);
            *cursor_y += rh_h;
        }

        let (row_cells, placed_h) =
            layout_row_cells(row, aligns, &col_widths, content_x, *cursor_y, false, bg);
        current_table_cells.extend(row_cells);
        *cursor_y += placed_h;
    }

    if !current_table_cells.is_empty() {
        page.items.push(LayoutItem::Table(LayoutTable {
            x: content_x,
            y: table_start_y,
            width: content_w,
            height: *cursor_y - table_start_y,
            cells: current_table_cells,
        }));
    }
    *cursor_y += 8.0;
}
