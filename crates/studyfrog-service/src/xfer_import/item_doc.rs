//! The document an imported item is written as.

use studyfrog_core::event::difficulty_from_name;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::priority::priority_from_name;
use studyfrog_core::status::status_from_name;
use studyfrog_core::uid::Uid;
use studyfrog_md::doc::{CardDoc, Doc, NoteDoc, QuestionDoc};
use studyfrog_md::extra::with_extra;

use crate::create::{IdSource, meta};
use crate::xfer_model::XItem;
use crate::xfer_plan::label;

/// Build the document for `item` under `uid`, recording unknown status, priority or difficulty words in `notes`.
pub(super) fn doc_of(item: &XItem, uid: Uid, ids: IdSource, notes: &mut Vec<String>) -> Doc {
    let title = label(item);
    let mut m = meta(&title, &item.tags, ids);
    m.uid = uid;
    let mut doc = match item.kind {
        ItemKind::Note => Doc::Note(NoteDoc {
            meta: m,
            rehearse_title: false,
            body: item.text.clone(),
            extra: Vec::new(),
        }),
        ItemKind::Card => Doc::Card(CardDoc {
            meta: m,
            reversible: false,
            front: item.text.clone(),
            back: item.answer.clone(),
            extra: Vec::new(),
        }),
        ItemKind::Question => Doc::Question(QuestionDoc {
            meta: m,
            prompt: item.text.clone(),
            reference: item.answer.clone(),
            accepted: Vec::new(),
            rubric: Vec::new(),
            min_score: studyfrog_core::items::DEFAULT_MIN_SCORE,
            extra: Vec::new(),
        }),
    };
    for (key, word, valid) in [
        (
            "status",
            &item.status,
            item.status
                .as_deref()
                .is_some_and(|w| status_from_name(w).is_some()),
        ),
        (
            "priority",
            &item.priority,
            item.priority
                .as_deref()
                .is_some_and(|w| priority_from_name(w).is_some()),
        ),
        (
            "difficulty",
            &item.difficulty,
            item.difficulty
                .as_deref()
                .is_some_and(|w| difficulty_from_name(w).is_some()),
        ),
    ] {
        match (word, valid) {
            (Some(w), true) => doc = with_extra(&doc, key, Some(w)),
            (Some(w), false) => notes.push(format!("{}: \"{w}\" is not a {key}", label(item))),
            _ => {}
        }
    }
    for (key, value) in &item.extra {
        doc = with_extra(&doc, key, Some(value));
    }
    if item.id.is_some() {
        doc
    } else {
        crate::create::with_new_defaults(doc)
    }
}
