//! Building the document for a new item: its kind-specific fields, and the choices the user made.

use studyfrog_core::event::difficulty_name;
use studyfrog_core::items::DEFAULT_MIN_SCORE;
use studyfrog_core::priority::priority_name;
use studyfrog_md::doc::{CardDoc, Doc, NoteDoc, QuestionDoc, StackDoc};
use studyfrog_md::extra::with_extra;

use crate::create::{IdSource, meta};
use crate::session::ServiceError;

use super::types::{NewItem, NewKind};

/// The document an item of this kind starts as, with the title, text and answer given.
pub(super) fn doc_of(item: &NewItem<'_>, title: &str, ids: IdSource) -> Result<Doc, ServiceError> {
    let m = meta(title, item.tags, ids);
    Ok(match item.kind {
        NewKind::Stack => Doc::Stack(StackDoc {
            meta: m,
            description: item.text.trim_end().to_owned(),
            body: String::new(),
            extra: Vec::new(),
        }),
        NewKind::Note => Doc::Note(NoteDoc {
            meta: m,
            rehearse_title: false,
            body: item.text.trim_end().to_owned(),
            extra: Vec::new(),
        }),
        NewKind::Card => Doc::Card(CardDoc {
            meta: m,
            reversible: false,
            front: item.text.trim_end().to_owned(),
            back: item.answer.trim_end().to_owned(),
            extra: Vec::new(),
        }),
        NewKind::Question => Doc::Question(QuestionDoc {
            meta: m,
            prompt: item.text.trim_end().to_owned(),
            reference: item.answer.trim_end().to_owned(),
            accepted: Vec::new(),
            rubric: Vec::new(),
            min_score: DEFAULT_MIN_SCORE,
            extra: Vec::new(),
        }),
    })
}

/// The document with the priority, difficulty and answer type the user chose.
pub(super) fn with_choices(doc: Doc, item: &NewItem<'_>) -> Doc {
    let doc = match item.answer_type {
        Some(stated) if item.kind == NewKind::Question => {
            with_extra(&doc, "answer_type", Some(stated))
        }
        _ => doc,
    };
    let doc = match item.priority {
        Some(p) => with_extra(&doc, "priority", Some(priority_name(p))),
        None => doc,
    };
    match item.difficulty {
        Some(d) => with_extra(&doc, "difficulty", Some(difficulty_name(d))),
        None => doc,
    }
}

/// The document with the hint the user wrote, when the item is a card or a question (STORY-0326).
pub(super) fn with_item_hint(doc: Doc, item: &NewItem<'_>) -> Doc {
    match item.kind {
        NewKind::Card | NewKind::Question => studyfrog_md::hint::with_hint(&doc, item.hint),
        _ => doc,
    }
}
