//! Pure document layout engine turning parsed Markdown blocks into paginated pages.

use studyfrog_md::blocks::{Block, plain_text};

use super::geometry::{content_box, page_size_dimensions};
use super::layout_dispatch::layout_block_list;
use super::primitives::{HeadingOutline, PagedDocument, new_layout_page};

pub use super::layout_options::{LayoutOptions, default_layout_options};

/// Collect the headings of the blocks as outline entries, before their pages are known.
fn scan_headings(blocks: &[Block]) -> Vec<HeadingOutline> {
    let mut headings = Vec::new();
    for b in blocks {
        if let Block::Heading { level, spans } = b {
            headings.push(HeadingOutline {
                title: plain_text(spans),
                level: *level,
                page_index: 0,
                y: 0.0,
            });
        }
    }
    headings
}

/// Pure function turning parsed Markdown blocks into a [`PagedDocument`] with no I/O.
pub fn layout_document(blocks: &[Block], options: &LayoutOptions) -> PagedDocument {
    let (w, h) = page_size_dimensions(options.geometry.size);
    let box_coords = content_box(&options.geometry);
    let content_top = box_coords.1;

    let has_toc = blocks.iter().any(|b| matches!(b, Block::Toc));
    let preliminary_headings = if has_toc {
        let mut p = new_layout_page(0, w, h);
        let mut ps = Vec::new();
        let mut cy = content_top;
        let mut dummy_outlines = Vec::new();
        let empty_toc = scan_headings(blocks);
        layout_block_list(
            blocks,
            &empty_toc,
            options.font_size,
            &mut p,
            &mut ps,
            &mut cy,
            &mut dummy_outlines,
            box_coords,
        );
        dummy_outlines
    } else {
        Vec::new()
    };

    let mut current_page = new_layout_page(0, w, h);
    let mut finished_pages = Vec::new();
    let mut cursor_y = content_top;
    let mut outlines = Vec::new();

    layout_block_list(
        blocks,
        &preliminary_headings,
        options.font_size,
        &mut current_page,
        &mut finished_pages,
        &mut cursor_y,
        &mut outlines,
        box_coords,
    );

    finished_pages.push(current_page);

    // Renumber pages
    for (i, p) in finished_pages.iter_mut().enumerate() {
        p.page_number = i;
    }

    let doc_title = options.title.clone().or_else(|| {
        outlines
            .iter()
            .find(|h| h.level == 1)
            .map(|h| h.title.clone())
    });

    PagedDocument {
        pages: finished_pages,
        headings: outlines,
        title: doc_title,
    }
}
