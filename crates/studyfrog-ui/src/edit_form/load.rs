//! Reads a document into an editor form: its text areas, its stated fields and its colour.

use crate::view::choice_body::stated_type;
use studyfrog_core::event::difficulty_from_name;
use studyfrog_core::item_color::{COLOR_FIELD, normalize_color};
use studyfrog_core::priority::priority_from_name;
use studyfrog_md::doc::Doc;
use studyfrog_md::extra::extra_value;
use studyfrog_md::names::extra_names;
use studyfrog_md::refs::references_of;
use studyfrog_md::status::status_of;

use super::types::{EditField, EditForm};

/// One text area with its label, its text and its visible rows.
fn field(label: &'static str, text: &str, rows: usize) -> EditField {
    EditField {
        label,
        text: text.to_owned(),
        rows,
    }
}

/// The catalogue key of the hint area's label; the editor translates it when it draws the area.
pub const HINT_LABEL_KEY: &str = "common-hint-label";

/// The hint area of a card or question (STORY-0326), with the document's hint as its text.
fn hint_field(doc: &Doc) -> EditField {
    field(HINT_LABEL_KEY, &studyfrog_md::hint::hint_of(doc), 4)
}

/// The form for a document.
pub fn form_from_doc(doc: &Doc) -> EditForm {
    let (meta, fields) = match doc {
        Doc::Note(d) => (&d.meta, vec![field("ui-modals-body", &d.body, 16)]),
        Doc::Card(d) => (
            &d.meta,
            vec![
                field("ui-modals-front", &d.front, 6),
                field("ui-modals-back", &d.back, 6),
                hint_field(doc),
            ],
        ),
        Doc::Question(d) => (
            &d.meta,
            vec![
                field("ui-modals-prompt", &d.prompt, 6),
                field("ui-modals-reference-answer", &d.reference, 6),
                hint_field(doc),
            ],
        ),
        Doc::Stack(d) => (
            &d.meta,
            vec![
                field("ui-modals-create-desc", &d.description, 2),
                field("ui-modals-body", &d.body, 10),
            ],
        ),
        Doc::Diary(d) => (&d.meta, vec![field("ui-modals-body", &d.body, 16)]),
    };
    EditForm {
        title: meta.title.clone(),
        tags: meta.tags.join(", "),
        fields,
        priority: extra_value(doc, "priority").and_then(|w| priority_from_name(&w)),
        difficulty: extra_value(doc, "difficulty").and_then(|w| difficulty_from_name(&w)),
        answer_type: stated_type(extra_value(doc, "answer_type").as_deref()),
        status: status_of(doc),
        subjects: extra_names(doc, "subjects"),
        referenced_by: references_of(doc),
        color: color_of(doc),
        occlusion: studyfrog_md::occlusion::occlusion_of(doc),
        comments: studyfrog_md::comments::comments_of(doc),
    }
}

/// The colour a document states, in its stored form.
pub(super) fn color_of(doc: &Doc) -> Option<String> {
    extra_value(doc, COLOR_FIELD).and_then(|c| normalize_color(&c))
}
