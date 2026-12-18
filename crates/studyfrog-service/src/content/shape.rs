//! Shaping a document into the rehearsal view: the prompt and answer each kind of item shows.

use studyfrog_core::format_fit::FitFormat;
use studyfrog_md::doc::{Doc, doc_meta};

use super::text::unescape_newlines;
use super::types::ItemContent;

/// The view of a document: its title, prompt, answer and comments, by the kind of document.
pub(super) fn content_of(doc: &Doc) -> ItemContent {
    let title = doc_meta(doc).title.clone();
    let comments = studyfrog_md::comments::comments_of(doc);
    let shown = |text: &str| unescape_newlines(text.trim_end());
    match doc {
        Doc::Card(c) => ItemContent {
            title,
            prompt: shown(&c.front),
            answer: shown(&c.back),
            comments,
            fit: Some(FitFormat::Card),
            ..Default::default()
        },
        Doc::Question(q) => ItemContent {
            title,
            prompt: shown(&q.prompt),
            answer: shown(&q.reference),
            comments,
            fit: Some(FitFormat::Question),
            ..Default::default()
        },
        Doc::Note(n) => ItemContent {
            prompt: title.clone(),
            title,
            answer: shown(&n.body),
            is_note: true,
            comments,
            ..Default::default()
        },
        Doc::Stack(s) => ItemContent {
            prompt: title.clone(),
            title,
            answer: shown(&s.description),
            is_note: true,
            comments,
            ..Default::default()
        },
        Doc::Diary(d) => ItemContent {
            prompt: title.clone(),
            title,
            answer: shown(&d.body),
            is_note: true,
            comments,
            ..Default::default()
        },
    }
}
