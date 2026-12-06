//! Validated [`RawFront`] plus body to [`Doc`].

use studyfrog_core::items::DEFAULT_MIN_SCORE;
use studyfrog_core::meta::Meta;

use crate::build_check::{invalid, list, text_ok, timestamp, unit_interval};
use crate::doc::{CardDoc, Doc, Kind, NoteDoc, QuestionDoc, RawEntry, StackDoc};
use crate::error::{ParseError, ParseErrorKind};
use crate::fence::Block;
use crate::parse::fail;
use crate::raw::RawFront;
use crate::sections::split_card_body;
use crate::ulid::parse_ulid;

/// The metadata of a document, taken from front-matter (id and title are required).
fn build_meta(raw: &mut RawFront, blocks: &[Block]) -> Result<Meta, ParseError> {
    let id = raw
        .id
        .take()
        .ok_or_else(|| fail(None, ParseErrorKind::MissingKey("id")))?;
    let uid = parse_ulid(&id).ok_or_else(|| invalid(blocks, "id", "not a 26-character ULID"))?;
    let title = raw
        .title
        .take()
        .ok_or_else(|| fail(None, ParseErrorKind::MissingKey("title")))?;
    if title.trim().is_empty() {
        return Err(invalid(blocks, "title", "must not be empty"));
    }
    text_ok(blocks, "title", &title)?;
    Ok(Meta {
        uid,
        title,
        tags: list(blocks, "tags", raw.tags.take())?,
        aliases: list(blocks, "aliases", raw.aliases.take())?,
        created: timestamp(blocks, "created", raw.created.take())?,
        updated: timestamp(blocks, "updated", raw.updated.take())?,
    })
}

/// A stack: its description and body, with no validation beyond the metadata.
fn build_stack(meta: Meta, raw: RawFront, extra: Vec<RawEntry>, body: &str) -> Doc {
    Doc::Stack(StackDoc {
        meta,
        description: raw.description.unwrap_or_default(),
        body: body.to_owned(),
        extra,
    })
}

/// A question: prompt and reference from the body, with its accepted answers and score.
fn build_question(
    meta: Meta,
    raw: RawFront,
    extra: Vec<RawEntry>,
    body: &str,
    blocks: &[Block],
) -> Result<Doc, ParseError> {
    let (prompt, reference) =
        split_card_body(body).ok_or_else(|| fail(None, ParseErrorKind::MissingSeparator))?;
    let min_score = unit_interval(
        blocks,
        "min_score",
        raw.min_score.unwrap_or(DEFAULT_MIN_SCORE),
        false,
    )?;
    Ok(Doc::Question(QuestionDoc {
        meta,
        prompt: prompt.to_owned(),
        reference: reference.to_owned(),
        accepted: list(blocks, "accepted", raw.accepted)?,
        rubric: list(blocks, "rubric", raw.rubric)?,
        min_score,
        extra,
    }))
}

/// Combine validated front-matter and the body into a document of `kind`.
pub fn build_doc(
    kind: Kind,
    mut raw: RawFront,
    extra: Vec<RawEntry>,
    body: &str,
    blocks: &[Block],
) -> Result<Doc, ParseError> {
    if kind == Kind::Diary {
        return crate::build_diary::build_diary(raw, extra, body, blocks);
    }
    let meta = build_meta(&mut raw, blocks)?;
    match kind {
        Kind::Stack => Ok(build_stack(meta, raw, extra, body)),
        Kind::Question => build_question(meta, raw, extra, body, blocks),
        Kind::Note => Ok(Doc::Note(NoteDoc {
            meta,
            rehearse_title: raw.rehearse_title.unwrap_or(false),
            body: body.to_owned(),
            extra,
        })),
        Kind::Card => {
            let (front, back) = split_card_body(body)
                .ok_or_else(|| fail(None, ParseErrorKind::MissingSeparator))?;
            let reversible = raw.reversible.unwrap_or(false);
            Ok(Doc::Card(CardDoc {
                meta,
                reversible,
                front: front.to_owned(),
                back: back.to_owned(),
                extra,
            }))
        }
        Kind::Diary => unreachable!(),
    }
}
