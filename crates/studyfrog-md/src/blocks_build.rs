//! The Markdown event walker behind [`parse_blocks`](crate::blocks::parse_blocks).

use pulldown_cmark::{Event, Options, Parser};

use crate::blocks::{Block, Link, ListItem, Span, Style};
use crate::blocks_table::TableAcc;
use crate::blocks_tags::{end, start};
use crate::blocks_text::{flush_text, style};
use crate::hue::Hue;

/// An open container: the root, a quote, a list or a list item.
pub(crate) enum Frame {
    Root(Vec<Block>),
    Quote(Vec<Block>),
    List {
        ordered: bool,
        start: u64,
        items: Vec<ListItem>,
    },
    Item(ListItem),
}

/// The state of one walk: the open frames, the pending text and styles, and the blocks.
#[derive(Default)]
pub(crate) struct Builder {
    pub(crate) stack: Vec<Frame>,
    pub(crate) spans: Vec<Span>,
    pub(crate) text: String,
    pub(crate) bold: u32,
    pub(crate) italic: u32,
    pub(crate) strike: u32,
    pub(crate) underline: u32,
    pub(crate) colors: Vec<Hue>,
    pub(crate) link: Option<Link>,
    pub(crate) soft_break: bool,
    pub(crate) code: Option<(String, String)>,
    pub(crate) heading: Option<u8>,
    pub(crate) table: Option<TableAcc>,
}

/// Add a finished block to the innermost open container.
pub(crate) fn push_block(b: &mut Builder, block: Block) {
    match b.stack.last_mut() {
        Some(Frame::Root(v) | Frame::Quote(v)) => v.push(block),
        Some(Frame::Item(item)) => item.blocks.push(block),
        _ => {}
    }
}

/// A paragraph that is only `[TOC]` asks for the table of contents.
fn is_toc(spans: &[Span]) -> bool {
    matches!(spans, [s] if s.link.is_none() && s.text.trim().eq_ignore_ascii_case("[toc]"))
}

/// A pending soft break becomes a space.
pub(crate) fn clear_break(b: &mut Builder) {
    if b.soft_break {
        b.text.push(' ');
        b.soft_break = false;
    }
}

/// Pending inline content that was not wrapped in a paragraph (tight list items) becomes one.
pub(crate) fn flush_paragraph(b: &mut Builder) {
    clear_break(b);
    flush_text(b);
    if !b.spans.is_empty() {
        let spans = std::mem::take(&mut b.spans);
        let block = if is_toc(&spans) {
            Block::Toc
        } else if let Some(list) = crate::blocks_list::parse_alpha_list(&spans) {
            list
        } else {
            Block::Paragraph(spans)
        };
        push_block(b, block);
    }
}

/// Handle one parser event.
fn event(b: &mut Builder, ev: Event) {
    match ev {
        Event::Start(tag) => (clear_break(b), start(b, tag)).1,
        Event::End(tag) => (clear_break(b), end(b, tag)).1,
        Event::Text(t) => {
            if b.soft_break {
                b.soft_break = false;
                if crate::blocks_list::is_alpha_marker(&t) {
                    b.text.push('\n');
                } else {
                    b.text.push(' ');
                }
            }
            match &mut b.code {
                Some((_, code)) => code.push_str(&t),
                None => b.text.push_str(&t),
            }
        }
        Event::Code(c) => {
            clear_break(b);
            flush_text(b);
            b.spans.push(Span {
                text: c.to_string(),
                style: Style {
                    code: true,
                    ..style(b)
                },
                link: b.link.clone(),
            });
        }
        Event::SoftBreak => b.soft_break = true,
        Event::HardBreak => {
            b.soft_break = false;
            b.text.push('\n');
        }
        Event::Html(t) | Event::InlineHtml(t) => crate::blocks_table::html(b, &t),
        Event::Rule => {
            flush_paragraph(b);
            push_block(b, Block::Rule);
        }
        Event::TaskListMarker(done) => {
            if let Some(Frame::Item(item)) = b.stack.last_mut() {
                item.checked = Some(done);
            }
        }
        _ => {}
    }
}

/// Walk the events of `markdown` into blocks.
pub(crate) fn build(markdown: &str) -> Vec<Block> {
    let mut b = Builder {
        stack: vec![Frame::Root(Vec::new())],
        ..Builder::default()
    };
    let options =
        Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES;
    for ev in Parser::new_ext(markdown, options) {
        event(&mut b, ev);
    }
    flush_paragraph(&mut b);
    match b.stack.into_iter().next() {
        Some(Frame::Root(blocks)) => blocks,
        _ => Vec::new(),
    }
}
