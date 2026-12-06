//! Start and end of each Markdown tag: frames for quotes, lists and items, and styles for inline text.

use pulldown_cmark::{CodeBlockKind, Tag, TagEnd};

use crate::blocks::{Block, Link, ListItem};
use crate::blocks_build::{Builder, Frame, flush_paragraph, push_block};
use crate::blocks_heading::level;
use crate::blocks_text::{end_image, flush_text};

/// Start of a tag: open its frame, or record its style or link.
pub(crate) fn start(b: &mut Builder, tag: Tag) {
    match tag {
        Tag::Heading { level: l, .. } => b.heading = Some(level(l)),
        Tag::BlockQuote(_) => {
            flush_paragraph(b);
            b.stack.push(Frame::Quote(Vec::new()));
        }
        Tag::List(first) => {
            flush_paragraph(b);
            b.stack.push(Frame::List {
                ordered: first.is_some(),
                start: first.unwrap_or(1),
                items: Vec::new(),
            });
        }
        Tag::Item => b.stack.push(Frame::Item(ListItem::default())),
        Tag::CodeBlock(kind) => {
            flush_paragraph(b);
            let lang = match kind {
                CodeBlockKind::Fenced(info) => info.to_string(),
                CodeBlockKind::Indented => String::new(),
            };
            b.code = Some((lang, String::new()));
        }
        Tag::Emphasis => (flush_text(b), b.italic += 1).1,
        Tag::Strong => (flush_text(b), b.bold += 1).1,
        Tag::Strikethrough => (flush_text(b), b.strike += 1).1,
        Tag::Image { dest_url, .. } => {
            flush_text(b);
            b.link = Some(Link::Image(dest_url.to_string()));
        }
        Tag::Link { dest_url, .. } => {
            flush_text(b);
            b.link = Some(Link::Url(dest_url.to_string()));
        }
        other => crate::blocks_table::start(b, &other),
    }
}

/// End of a tag: close its frame and push the finished block.
pub(crate) fn end(b: &mut Builder, tag: TagEnd) {
    match tag {
        TagEnd::Paragraph => flush_paragraph(b),
        TagEnd::Heading(_) => {
            flush_text(b);
            let spans = std::mem::take(&mut b.spans);
            let level = b.heading.take().unwrap_or(1);
            push_block(b, Block::Heading { level, spans });
        }
        TagEnd::BlockQuote(_) => {
            flush_paragraph(b);
            if let Some(Frame::Quote(v)) = b.stack.pop() {
                push_block(b, Block::Quote(v));
            }
        }
        TagEnd::List(_) => {
            if let Some(Frame::List {
                ordered,
                start,
                items,
            }) = b.stack.pop()
            {
                push_block(
                    b,
                    Block::List {
                        ordered,
                        start,
                        items,
                    },
                );
            }
        }
        TagEnd::Item => {
            flush_paragraph(b);
            if let Some(Frame::Item(item)) = b.stack.pop()
                && let Some(Frame::List { items, .. }) = b.stack.last_mut()
            {
                items.push(item);
            }
        }
        TagEnd::CodeBlock => {
            if let Some((lang, mut text)) = b.code.take() {
                if text.contains('\t') {
                    text = text.replace('\t', "    ");
                }
                let tokens = crate::highlight::highlight(&lang, &text);
                push_block(b, Block::Code { lang, text, tokens });
            }
        }
        TagEnd::Emphasis => (flush_text(b), b.italic = b.italic.saturating_sub(1)).1,
        TagEnd::Strong => (flush_text(b), b.bold = b.bold.saturating_sub(1)).1,
        TagEnd::Strikethrough => (flush_text(b), b.strike = b.strike.saturating_sub(1)).1,
        TagEnd::Image => end_image(b),
        TagEnd::Link => {
            flush_text(b);
            b.link = None;
        }
        other => crate::blocks_table::end(b, other),
    }
}
