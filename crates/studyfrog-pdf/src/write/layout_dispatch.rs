//! Dispatch of parsed Markdown blocks to the layout routine of each kind.

use studyfrog_md::blocks::{Block, Link, Span};

use super::layout_blocks::{layout_heading, layout_image, layout_paragraph, layout_rule};
use super::layout_code::layout_code_block;
use super::layout_lists::{layout_list_item, layout_quote};
use super::layout_table::layout_table_block;
use super::layout_toc::layout_toc_block;
use super::primitives::{HeadingOutline, LayoutPage};

/// Lay out a list of blocks in order, recursing into quotes and list items.
#[allow(clippy::too_many_arguments)]
pub(super) fn layout_block_list(
    blocks: &[Block],
    toc_headings: &[HeadingOutline],
    font_size: f32,
    page: &mut LayoutPage,
    pages: &mut Vec<LayoutPage>,
    cursor_y: &mut f32,
    outlines: &mut Vec<HeadingOutline>,
    box_coords: (f32, f32, f32, f32),
) {
    for block in blocks {
        match block {
            Block::Heading { level, spans } => {
                layout_heading(*level, spans, page, pages, cursor_y, outlines, box_coords);
            }
            Block::Paragraph(spans) => {
                if let [
                    Span {
                        text,
                        link: Some(Link::Image(path)),
                        ..
                    },
                ] = spans.as_slice()
                {
                    layout_image(text, path, page, pages, cursor_y, box_coords);
                    continue;
                }
                layout_paragraph(spans, font_size, page, pages, cursor_y, box_coords);
            }
            Block::Code { lang, text, tokens } => {
                layout_code_block(lang, text, tokens, page, pages, cursor_y, box_coords);
            }
            Block::Quote(inner) => {
                layout_quote(
                    inner,
                    page,
                    pages,
                    cursor_y,
                    &mut |sub, p, ps, cy, outs, bounds| {
                        layout_block_list(sub, toc_headings, font_size, p, ps, cy, outs, bounds);
                    },
                    outlines,
                    box_coords,
                );
            }
            Block::List {
                ordered,
                start,
                items,
            } => {
                let mut num = *start;
                for item in items {
                    let marker = item.marker.clone().unwrap_or_else(|| {
                        if *ordered {
                            let m = format!("{num}.");
                            num += 1;
                            m
                        } else {
                            "•".to_string()
                        }
                    });
                    layout_list_item(
                        &marker,
                        item.checked,
                        item,
                        0,
                        page,
                        pages,
                        cursor_y,
                        &mut |sub, p, ps, cy, outs, bounds| {
                            layout_block_list(
                                sub,
                                toc_headings,
                                font_size,
                                p,
                                ps,
                                cy,
                                outs,
                                bounds,
                            );
                        },
                        outlines,
                        box_coords,
                    );
                }
            }
            Block::Rule => {
                layout_rule(page, pages, cursor_y, box_coords);
            }
            Block::Table {
                aligns,
                header,
                rows,
            } => {
                layout_table_block(aligns, header, rows, page, pages, cursor_y, box_coords);
            }
            Block::Toc => {
                layout_toc_block(toc_headings, page, pages, cursor_y, box_coords);
            }
        }
    }
}
