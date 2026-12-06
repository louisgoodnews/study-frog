//! Front-matter of each document kind, built from the typed document. Used by [`crate::render`].

use studyfrog_core::meta::Meta;

use crate::doc::{Kind, kind_name};
use crate::error::RenderError;
use crate::raw::RawFront;
use crate::rfc3339::format_rfc3339;
use crate::ulid::format_ulid;
use studyfrog_core::time::UnixMs;

/// The list as an owned vector, or `None` when it is empty (the key is then omitted).
pub(crate) fn non_empty(items: &[String]) -> Option<Vec<String>> {
    (!items.is_empty()).then(|| items.to_vec())
}

/// The identifiers of `list` as text, or `None` when it is empty.
fn uids(list: &[studyfrog_core::uid::Uid]) -> Option<Vec<String>> {
    (!list.is_empty()).then(|| list.iter().map(|u| format_ulid(*u)).collect())
}

/// The 1 to 5 score of `key` in a diary's ratings, if it has one.
fn rating_score(
    ratings: &std::collections::BTreeMap<String, studyfrog_core::diary::RatingValue>,
    key: &str,
) -> Option<u8> {
    match ratings.get(key) {
        Some(studyfrog_core::diary::RatingValue::Int(n)) if (1..=5).contains(n) => Some(*n as u8),
        _ => None,
    }
}

/// Front-matter of a diary entry.
pub(crate) fn raw_for_diary(d: &crate::doc::DiaryDoc) -> Result<RawFront, RenderError> {
    Ok(RawFront {
        id: Some(format_ulid(d.meta.uid)),
        kind: Some("diary".to_owned()),
        date: Some(studyfrog_core::civil::format_date(d.date)),
        title: d.custom_title.clone(),
        tags: non_empty(&d.meta.tags),
        aliases: non_empty(&d.meta.aliases),
        created: stamp(d.meta.created)?,
        updated: stamp(d.meta.updated)?,
        study_minutes: d.study_minutes,
        performance: rating_score(&d.ratings, "performance"),
        success: rating_score(&d.ratings, "success"),
        confidence: rating_score(&d.ratings, "confidence"),
        effort: rating_score(&d.ratings, "effort"),
        focus: rating_score(&d.ratings, "focus"),
        energy: rating_score(&d.ratings, "energy"),
        difficulty: rating_score(&d.ratings, "difficulty"),
        satisfaction: rating_score(&d.ratings, "satisfaction"),
        understanding: rating_score(&d.ratings, "understanding"),
        mood: rating_score(&d.ratings, "mood"),
        stress: rating_score(&d.ratings, "stress"),
        motivation: rating_score(&d.ratings, "motivation"),
        sleep: rating_score(&d.ratings, "sleep"),
        runs: uids(&d.runs),
        stacks: non_empty(&d.stacks),
        items: uids(&d.items),
        exams: non_empty(&d.exams),
        ..RawFront::default()
    })
}

/// Format an optional instant as RFC 3339 text, failing when it is out of range.
fn stamp(at: Option<UnixMs>) -> Result<Option<String>, RenderError> {
    at.map(|t| format_rfc3339(t).ok_or(RenderError::TimestampOutOfRange))
        .transpose()
}

/// Front-matter common to every kind of document.
pub(crate) fn raw_for(kind: Kind, meta: &Meta) -> Result<RawFront, RenderError> {
    Ok(RawFront {
        id: Some(format_ulid(meta.uid)),
        kind: Some(kind_name(kind).to_owned()),
        title: Some(meta.title.clone()),
        tags: non_empty(&meta.tags),
        aliases: non_empty(&meta.aliases),
        created: stamp(meta.created)?,
        updated: stamp(meta.updated)?,
        ..RawFront::default()
    })
}
