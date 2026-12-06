//! Conversion between a [`DiaryDoc`] and the domain diary entry. Re-exported from [`crate::build_diary`].

use studyfrog_core::civil::format_date;
use studyfrog_core::meta::Meta;

use crate::doc::{DiaryDoc, RawEntry};

/// Convert a [`DiaryDoc`] to a domain [`studyfrog_core::diary::DiaryEntry`].
pub fn diary_doc_to_entry(doc: &DiaryDoc) -> studyfrog_core::diary::DiaryEntry {
    studyfrog_core::diary::DiaryEntry {
        uid: doc.meta.uid,
        date: doc.date,
        title: doc.custom_title.clone(),
        created: doc.meta.created,
        updated: doc.meta.updated,
        study_minutes: doc.study_minutes,
        tags: doc.meta.tags.clone(),
        ratings: doc.ratings.clone(),
        runs: doc.runs.clone(),
        stacks: doc.stacks.clone(),
        items: doc.items.clone(),
        exams: doc.exams.clone(),
        content: doc.body.clone(),
    }
}

/// Convert a domain [`studyfrog_core::diary::DiaryEntry`] and unknown extra keys into a [`DiaryDoc`].
pub fn diary_entry_to_doc(
    entry: &studyfrog_core::diary::DiaryEntry,
    extra: Vec<RawEntry>,
) -> DiaryDoc {
    let title = entry
        .title
        .clone()
        .unwrap_or_else(|| format!("Diary: {}", format_date(entry.date)));
    DiaryDoc {
        meta: Meta {
            uid: entry.uid,
            title,
            tags: entry.tags.clone(),
            aliases: Vec::new(),
            created: entry.created,
            updated: entry.updated,
        },
        date: entry.date,
        custom_title: entry.title.clone(),
        study_minutes: entry.study_minutes,
        ratings: entry.ratings.clone(),
        runs: entry.runs.clone(),
        stacks: entry.stacks.clone(),
        items: entry.items.clone(),
        exams: entry.exams.clone(),
        body: entry.content.clone(),
        extra,
    }
}
