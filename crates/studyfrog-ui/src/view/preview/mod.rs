//! Drawing the preview blocks. The blocks are parsed once when the text changes, never per frame.
use eframe::egui;
use studyfrog_md::blocks::Block;

use crate::msg::Msg;
use crate::view::preview_rich as rich;

mod list;
mod spans;

use list::{list_item, marker};
pub(super) use spans::spans_line;

/// Set (as a temporary flag of the frame) by the rehearsal card (STORY-0195).
#[derive(Clone, Copy)]
pub struct WideProse;

/// Draw `blocks`; clicking a wikilink pushes [`Msg::Editor(MsgEditor::OpenLink)`].
pub fn draw_blocks(ui: &mut egui::Ui, blocks: &[Block], out: &mut Vec<Msg>) {
    crate::picture_card::begin(ui.ctx());
    let toc = if blocks.iter().any(|b| matches!(b, Block::Toc)) {
        rich::headings(blocks)
    } else {
        Vec::new()
    };
    draw_all(ui, blocks, out, &toc);
}

/// Draw each block of a list in order, with the same table of contents.
fn draw_all(ui: &mut egui::Ui, blocks: &[Block], out: &mut Vec<Msg>, toc: &[rich::Heading]) {
    for block in blocks {
        draw_block(ui, block, out, toc);
    }
}

/// Draw one block by its kind: headings, tables, code, quotes, lists, paragraphs and rules.
fn draw_block(ui: &mut egui::Ui, block: &Block, out: &mut Vec<Msg>, toc: &[rich::Heading]) {
    match block {
        Block::Heading { level, spans } => rich::heading(ui, (*level, spans), out),
        Block::Table {
            aligns,
            header,
            rows,
        } => rich::table(ui, (aligns, header, rows), out),
        Block::Toc => rich::toc(ui, toc),
        Block::Paragraph(spans) => {
            ui.scope(|ui| spans_line(ui, spans, None, out));
        }
        Block::Code { text, tokens, .. } => rich::code(ui, text, tokens),
        Block::Quote(inner) => {
            ui.indent("quote", |ui| draw_all(ui, inner, out, toc));
        }
        Block::List {
            ordered,
            start,
            items,
        } => {
            for (i, item) in items.iter().enumerate() {
                list_item(ui, item, marker(item, *ordered, *start, i), (out, toc));
            }
        }
        Block::Rule => {
            ui.separator();
        }
    }
}
