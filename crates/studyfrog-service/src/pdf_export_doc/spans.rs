//! Resolves the wikilinks and pictures of one span, and of every span in a block, for the export.

use std::collections::HashMap;

use studyfrog_md::blocks::{Block, Link, Span};
use studyfrog_md::ulid::format_ulid;
use studyfrog_store::overview::resolve_title;

use super::paths::resolve_image_file;
use crate::session::VaultSession;

/// Resolves the link of one span: a wikilink to its page title, or a picture to its file or a placeholder.
fn resolve_span(
    span: &mut Span,
    session: &VaultSession,
    in_export_titles: &HashMap<String, String>,
    warnings: &mut Vec<String>,
) {
    if let Some(ref link) = span.link.clone() {
        match link {
            Link::Wiki(target) => {
                let target_key = target.trim().to_ascii_lowercase();
                if let Some(canonical) = in_export_titles.get(&target_key) {
                    span.text = canonical.clone();
                    span.link = Some(Link::Wiki(canonical.clone()));
                } else if let Ok(Some(uid)) = resolve_title(&session.conn, target) {
                    let id_str = format_ulid(uid);
                    if let Some(canonical) = in_export_titles.get(&id_str) {
                        span.text = canonical.clone();
                        span.link = Some(Link::Wiki(canonical.clone()));
                    } else {
                        let sql = "SELECT title FROM item WHERE uid = ?1";
                        if let Ok(title) = session
                            .conn
                            .query_row(sql, [id_str], |r| r.get::<_, String>(0))
                        {
                            span.text = title;
                        }
                        span.link = None;
                    }
                } else {
                    span.link = None;
                }
            }
            Link::Image(path) => {
                if let Some(found_rel) = resolve_image_file(&session.root, path) {
                    span.link = Some(Link::Image(found_rel));
                } else {
                    let alt = if span.text.is_empty() {
                        path.as_str()
                    } else {
                        span.text.as_str()
                    };
                    warnings.push(format!("Missing picture: {path} ({alt})"));
                    span.text = format!("[Missing picture: {alt}]");
                    span.style.italic = true;
                    span.link = None;
                }
            }
            Link::Url(_) => {}
        }
    }
}

/// Resolves the links of every span in one block, including those in quotes, lists and tables.
pub(super) fn resolve_spans_in_block(
    block: &mut Block,
    session: &VaultSession,
    in_export_titles: &HashMap<String, String>,
    warnings: &mut Vec<String>,
) {
    match block {
        Block::Heading { spans, .. } | Block::Paragraph(spans) => {
            for span in spans {
                resolve_span(span, session, in_export_titles, warnings);
            }
        }
        Block::Quote(children) => {
            for child in children {
                resolve_spans_in_block(child, session, in_export_titles, warnings);
            }
        }
        Block::List { items, .. } => {
            for item in items {
                for b in &mut item.blocks {
                    resolve_spans_in_block(b, session, in_export_titles, warnings);
                }
            }
        }
        Block::Table { header, rows, .. } => {
            for cell in header {
                for span in cell {
                    resolve_span(span, session, in_export_titles, warnings);
                }
            }
            for row in rows {
                for cell in row {
                    for span in cell {
                        resolve_span(span, session, in_export_titles, warnings);
                    }
                }
            }
        }
        Block::Code { .. } | Block::Rule | Block::Toc => {}
    }
}
