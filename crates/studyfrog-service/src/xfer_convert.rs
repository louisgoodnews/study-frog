//! Converting between internal `Bundle` and standard interchange `ExportDoc` (TASK-0220).

use studyfrog_core::plan::{item_kind_from_name, item_kind_name};
use studyfrog_core::review::{Rating, rating_from_value, rating_value};
use studyfrog_md::ulid::{format_ulid, parse_ulid};

use crate::xfer_doc::{
    ExportAverage, ExportDoc, ExportItem, ExportReview, ExportStack, ExportStackMemory, FORMAT,
    VERSION,
};
use crate::xfer_model::{Bundle, XAverage, XItem, XReview, XStack, XStackMemory};

/// The rating words of an import with their numbers, from again (1) to easy (4).
const RATINGS: [(&str, u8); 4] = [("again", 1), ("hard", 2), ("good", 3), ("easy", 4)];

/// The rating word for a rating, such as `good` for 3.
fn rating_word(r: Rating) -> &'static str {
    RATINGS
        .iter()
        .find(|(_, v)| *v == rating_value(r))
        .map_or("good", |(w, _)| w)
}

/// The rating for a rating word such as `good`, or None when the word is not a rating.
fn rating_from_word(w: &str) -> Option<Rating> {
    RATINGS
        .iter()
        .find(|(word, _)| *word == w)
        .and_then(|(_, v)| rating_from_value(*v))
}

/// Converts a transfer item to its export form, with scheduling data only when it is asked for.
fn item_to_export(i: &XItem, scheduling: bool) -> ExportItem {
    let (average, stacks, reviews) = if scheduling {
        let avg = i.average.as_ref().map(|a| ExportAverage {
            familiarity: a.familiarity,
            difficulty: a.difficulty,
        });
        let mems = i
            .stacks
            .iter()
            .map(|s| ExportStackMemory {
                stack: s.stack.clone(),
                source: s.source.clone(),
                difficulty: s.difficulty,
                familiarity: s.familiarity,
                due: s.due,
            })
            .collect();
        let revs = i
            .reviews
            .iter()
            .map(|r| ExportReview {
                at: r.at_ms,
                rating: rating_word(r.rating).to_owned(),
                elapsed_days: r.elapsed_days,
            })
            .collect();
        (avg, mems, revs)
    } else {
        (None, Vec::new(), Vec::new())
    };

    let answer_type = i
        .extra
        .iter()
        .find(|(k, _)| k == "answer_type")
        .map(|(_, v)| v.clone());

    ExportItem {
        kind: item_kind_name(i.kind).to_owned(),
        title: i.title.clone(),
        stack: i.stack.clone(),
        text: i.text.clone(),
        answer: i.answer.clone(),
        tags: i.tags.clone(),
        also_in: i.also_in.clone(),
        id: i.id.map(format_ulid),
        status: i.status.clone(),
        priority: i.priority.clone(),
        difficulty: i.difficulty.clone(),
        answer_type,
        average,
        stacks,
        reviews,
    }
}

/// Build an `ExportDoc` from a `Bundle`.
pub fn export_doc_from_bundle(b: &Bundle, exported: &str) -> ExportDoc {
    let stacks = b
        .stacks
        .iter()
        .map(|s| ExportStack {
            folder: s.folder.clone(),
            title: s.title.clone(),
            description: s.description.clone(),
        })
        .collect();

    let items = b
        .items
        .iter()
        .map(|i| item_to_export(i, b.scheduling))
        .collect();

    ExportDoc {
        format: FORMAT.to_owned(),
        version: VERSION,
        exported: exported.to_owned(),
        scheduling: b.scheduling,
        stacks,
        items,
    }
}

mod from_export;
pub use from_export::*;
