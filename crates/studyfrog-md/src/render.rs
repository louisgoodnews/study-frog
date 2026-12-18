//! [`Doc`] to text. Known keys are written in canonical order, defaults omitted; unknown keys
//! follow verbatim in their original relative order.

use std::borrow::Cow;

use crate::doc::{Doc, Kind, RawEntry};
use crate::error::RenderError;
use crate::raw::RawFront;
use crate::render_front::{non_empty, raw_for, raw_for_diary};
use crate::sections::{join_card_body, split_card_body};
use studyfrog_core::items::DEFAULT_MIN_SCORE;

/// Front/back text must survive a split at the separator, or the file would not round-trip.
fn card_body(front: &str, back: &str) -> Result<String, RenderError> {
    let body = join_card_body(front, back);
    match split_card_body(&body) {
        Some((f, b)) if f == front && b == back => Ok(body),
        _ => Err(RenderError::AmbiguousSeparator),
    }
}

/// Front-matter, unknown keys and body of one document.
type Parts<'a> = (RawFront, &'a [RawEntry], Cow<'a, str>);

/// Splits a document into the front matter and body parts that are written out.
fn parts(doc: &Doc) -> Result<Parts<'_>, RenderError> {
    match doc {
        Doc::Stack(d) => {
            let raw = RawFront {
                description: Some(d.description.clone()).filter(|x| !x.is_empty()),
                ..raw_for(Kind::Stack, &d.meta)?
            };
            Ok((raw, &d.extra, Cow::Borrowed(&d.body)))
        }
        Doc::Note(d) => {
            let raw = RawFront {
                rehearse_title: d.rehearse_title.then_some(true),
                ..raw_for(Kind::Note, &d.meta)?
            };
            Ok((raw, &d.extra, Cow::Borrowed(&d.body)))
        }
        Doc::Card(d) => {
            let raw = RawFront {
                reversible: d.reversible.then_some(true),
                ..raw_for(Kind::Card, &d.meta)?
            };
            Ok((raw, &d.extra, Cow::Owned(card_body(&d.front, &d.back)?)))
        }
        Doc::Question(d) => {
            let raw = RawFront {
                accepted: non_empty(&d.accepted),
                rubric: non_empty(&d.rubric),
                min_score: Some(d.min_score)
                    .filter(|m| (*m - DEFAULT_MIN_SCORE).abs() > f32::EPSILON),
                ..raw_for(Kind::Question, &d.meta)?
            };
            Ok((
                raw,
                &d.extra,
                Cow::Owned(card_body(&d.prompt, &d.reference)?),
            ))
        }
        Doc::Diary(d) => {
            let raw = raw_for_diary(d)?;
            Ok((raw, &d.extra, Cow::Borrowed(&d.body)))
        }
    }
}

/// Render a document to file text.
pub fn render_doc(doc: &Doc) -> Result<String, RenderError> {
    let (raw, extra, body) = parts(doc)?;
    let yaml = serde_saphyr::to_string(&raw).map_err(|e| RenderError::Yaml(e.to_string()))?;
    let mut out = String::with_capacity(yaml.len() + body.len() + 16);
    out.push_str("---\n");
    out.push_str(&yaml);
    if !yaml.ends_with('\n') {
        out.push('\n');
    }
    for entry in extra {
        out.push_str(&entry.text);
        if !entry.text.ends_with('\n') {
            out.push('\n');
        }
    }
    out.push_str("---\n");
    out.push_str(&body);
    Ok(out)
}
