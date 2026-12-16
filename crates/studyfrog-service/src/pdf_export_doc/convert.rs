//! Turns one loaded vault document into laid-out blocks, showing the answer or not, with links and pictures resolved.

use std::collections::HashMap;

use studyfrog_core::uid::Uid;
use studyfrog_md::blocks::{Block, Span, Style, parse_blocks};
use studyfrog_md::doc::{Doc, doc_meta};
use studyfrog_md::ulid::format_ulid;

use super::spans::resolve_spans_in_block;
use crate::document::load_document;
use crate::pdf_export_types::PdfExportError;
use crate::session::VaultSession;

/// The blocks of a document's content, with the answer after a rule when answers are shown.
fn doc_content_blocks(doc: &Doc, show_answers: bool) -> Vec<Block> {
    match doc {
        Doc::Note(d) => parse_blocks(&d.body),
        Doc::Stack(d) => parse_blocks(&d.body),
        Doc::Diary(d) => parse_blocks(&d.body),
        Doc::Card(d) => {
            let mut blocks = parse_blocks(&d.front);
            if show_answers && !d.back.trim().is_empty() {
                blocks.push(Block::Rule);
                blocks.extend(parse_blocks(&d.back));
            }
            blocks
        }
        Doc::Question(d) => {
            let mut blocks = parse_blocks(&d.prompt);
            if show_answers && !d.reference.trim().is_empty() {
                blocks.push(Block::Rule);
                blocks.extend(parse_blocks(&d.reference));
            }
            blocks
        }
    }
}

/// Convert a loaded vault document into laid-out blocks with links and pictures resolved.
pub fn convert_doc_to_blocks(
    session: &VaultSession,
    uid: Uid,
    in_export_titles: &HashMap<String, String>,
    show_answers: bool,
    warnings: &mut Vec<String>,
) -> Result<Vec<Block>, PdfExportError> {
    let loaded = load_document(session, uid).map_err(|e| {
        PdfExportError::Io(format!("could not load item {}: {e}", format_ulid(uid)))
    })?;
    let title = doc_meta(&loaded.doc).title.clone();

    let mut item_blocks = Vec::new();
    item_blocks.push(Block::Heading {
        level: 1,
        spans: vec![Span {
            text: title,
            style: Style {
                bold: true,
                ..Default::default()
            },
            link: None,
        }],
    });

    let mut body = doc_content_blocks(&loaded.doc, show_answers);
    for b in &mut body {
        resolve_spans_in_block(b, session, in_export_titles, warnings);
    }
    item_blocks.extend(body);

    Ok(item_blocks)
}
