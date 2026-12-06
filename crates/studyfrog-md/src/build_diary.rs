//! Validating and constructing [`DiaryDoc`].

use studyfrog_core::civil::{format_date, parse_date};
use studyfrog_core::meta::Meta;
use studyfrog_core::uid::Uid;

use crate::build_check::{invalid, list, text_ok, timestamp};
pub use crate::diary_entry::{diary_doc_to_entry, diary_entry_to_doc};
use crate::diary_ratings::{extract_custom_ratings, parse_standard_ratings};
use crate::doc::{DiaryDoc, Doc, RawEntry};
use crate::error::{ParseError, ParseErrorKind};
use crate::fence::Block;
use crate::parse::fail;
use crate::raw::RawFront;
use crate::ulid::parse_ulid;

/// The ULIDs of a list of linked items; an invalid one fails the whole key.
fn uid_list(
    blocks: &[Block],
    key: &str,
    items: Option<Vec<String>>,
) -> Result<Vec<Uid>, ParseError> {
    let items = items.unwrap_or_default();
    let mut uids = Vec::with_capacity(items.len());
    for item in &items {
        let uid = parse_ulid(item)
            .ok_or_else(|| invalid(blocks, key, "must be a valid 26-character ULID"))?;
        uids.push(uid);
    }
    Ok(uids)
}

/// Construct a [`DiaryDoc`].
pub fn build_diary(
    mut raw: RawFront,
    extra: Vec<RawEntry>,
    body: &str,
    blocks: &[Block],
) -> Result<Doc, ParseError> {
    let id = raw
        .id
        .take()
        .ok_or_else(|| fail(None, ParseErrorKind::MissingKey("id")))?;
    let uid = parse_ulid(&id).ok_or_else(|| invalid(blocks, "id", "not a 26-character ULID"))?;
    let date_str = raw
        .date
        .take()
        .ok_or_else(|| fail(None, ParseErrorKind::MissingKey("date")))?;
    let date = parse_date(&date_str)
        .ok_or_else(|| invalid(blocks, "date", "must be an ISO date YYYY-MM-DD"))?;

    let custom_title = match raw.title.take() {
        Some(t) => {
            if t.trim().is_empty() {
                return Err(invalid(blocks, "title", "must not be empty"));
            }
            text_ok(blocks, "title", &t)?;
            Some(t)
        }
        None => None,
    };
    let title = custom_title
        .clone()
        .unwrap_or_else(|| format!("Diary: {}", format_date(date)));

    let meta = Meta {
        uid,
        title,
        tags: list(blocks, "tags", raw.tags.take())?,
        aliases: list(blocks, "aliases", raw.aliases.take())?,
        created: timestamp(blocks, "created", raw.created.take())?,
        updated: timestamp(blocks, "updated", raw.updated.take())?,
    };

    let mut ratings = parse_standard_ratings(&raw, blocks)?;
    for (k, v) in extract_custom_ratings(&extra) {
        ratings.entry(k).or_insert(v);
    }

    let runs = uid_list(blocks, "runs", raw.runs.take())?;
    let stacks = list(blocks, "stacks", raw.stacks.take())?;
    let items = uid_list(blocks, "items", raw.items.take())?;
    let exams = list(blocks, "exams", raw.exams.take())?;

    Ok(Doc::Diary(DiaryDoc {
        meta,
        date,
        custom_title,
        study_minutes: raw.study_minutes,
        ratings,
        runs,
        stacks,
        items,
        exams,
        body: body.to_owned(),
        extra,
    }))
}
