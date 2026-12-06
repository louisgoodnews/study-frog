//! Layout and pagination for syntax-highlighted code blocks.

use studyfrog_md::highlight::Token;

use super::code_runs::{split_token_runs, wrap_code_lines};
use super::primitives::{LayoutCodeBlock, LayoutItem, LayoutPage, TextLine};

/// Line height of a code line in points.
const CODE_LINE_HEIGHT: f32 = 11.0;
/// Horizontal padding inside a code box in points.
const CODE_PAD_X: f32 = 8.0;
/// Vertical padding inside a code box in points.
const CODE_PAD_Y: f32 = 6.0;

/// Layout a code block onto the page, splitting across page boundaries if necessary.
#[allow(clippy::too_many_arguments)]
pub fn layout_code_block(
    lang: &str,
    text: &str,
    tokens: &[Token],
    page: &mut LayoutPage,
    pages: &mut Vec<LayoutPage>,
    cursor_y: &mut f32,
    (content_x, content_top, content_w, content_h): (f32, f32, f32, f32),
) {
    let inner_w = content_w - CODE_PAD_X * 2.0;
    let raw_runs = split_token_runs(text, tokens);
    let code_lines = wrap_code_lines(raw_runs, inner_w);
    let mut line_idx = 0;
    let mut is_cont = false;

    while line_idx < code_lines.len() {
        let space_left = content_h - *cursor_y;
        if space_left < CODE_PAD_Y * 2.0 + CODE_LINE_HEIGHT {
            pages.push(std::mem::replace(
                page,
                super::primitives::new_layout_page(pages.len() + 1, page.width, page.height),
            ));
            *cursor_y = content_top;
            is_cont = true;
        }

        let avail_lines = (((content_h - *cursor_y - CODE_PAD_Y * 2.0) / CODE_LINE_HEIGHT).floor()
            as usize)
            .max(1);
        let end_idx = (line_idx + avail_lines).min(code_lines.len());
        let slice = &code_lines[line_idx..end_idx];

        let box_y = *cursor_y;
        let mut placed_lines = Vec::new();
        let mut cur_line_y = box_y + CODE_PAD_Y;

        for line_runs in slice {
            placed_lines.push(TextLine {
                x: content_x + CODE_PAD_X,
                y: cur_line_y,
                runs: line_runs.clone(),
                height: CODE_LINE_HEIGHT,
                baseline: CODE_LINE_HEIGHT * 0.75,
            });
            cur_line_y += CODE_LINE_HEIGHT;
        }

        let box_h = cur_line_y - box_y + CODE_PAD_Y;
        page.items.push(LayoutItem::CodeBox(LayoutCodeBlock {
            x: content_x,
            y: box_y,
            width: content_w,
            height: box_h,
            lines: placed_lines,
            lang: lang.to_string(),
            continued: is_cont,
        }));

        *cursor_y = box_y + box_h + 8.0;
        line_idx = end_idx;
        is_cont = true;
    }
}
