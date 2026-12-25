//! The editor's form: the editable parts of a document as text, and the way back to a document.
//! Everything else in the file (unknown front-matter keys, ids, timestamps) is carried over by
//! cloning the original document, so editing can never drop it. Pure.

use crate::view::choice_body::{AnswerType, answer_type_name, body_refusal};
use crate::view::help::tr;
use studyfrog_core::event::difficulty_name;
use studyfrog_core::item_color::{COLOR_FIELD, color_front_matter};
use studyfrog_core::priority::priority_name;
use studyfrog_md::doc::Doc;
use studyfrog_md::extra::with_extra;
use studyfrog_md::names::with_extra_names;
use studyfrog_md::refs::with_references;
use studyfrog_md::status::{status_of, with_status};

mod checks;
mod load;
mod types;

pub use load::form_from_doc;
pub use types::{EditAction, EditField, EditForm};

use checks::{single_line, tags_of};
use load::color_of;

/// The text of the form's `i`-th text area, or the empty string when there is none.
fn text(form: &EditForm, i: usize) -> String {
    form.fields
        .get(i)
        .map(|f| f.text.clone())
        .unwrap_or_default()
}

/// The document with the form's values applied; everything the form does not show is kept.
pub fn apply_form(doc: &Doc, form: &EditForm) -> Result<Doc, String> {
    if form.title.trim().is_empty() {
        return Err(tr("ui-editor-val-empty-title"));
    }
    single_line(&tr("ui-editor-val-field-title"), &form.title)?;
    let tags = tags_of(&form.tags)?;
    if matches!(doc, Doc::Question(_)) {
        // STORY-0224: a choice question whose options disagree with its answer type is not saved silently.
        if let Some(reason) = body_refusal(form.answer_type, &text(form, 0)) {
            return Err(reason);
        }
    }
    let mut out = doc.clone();
    match &mut out {
        Doc::Note(d) => {
            (d.meta.title, d.meta.tags, d.body) = (form.title.clone(), tags, text(form, 0))
        }
        Doc::Card(d) => {
            (d.meta.title, d.meta.tags) = (form.title.clone(), tags);
            (d.front, d.back) = (text(form, 0), text(form, 1));
        }
        Doc::Question(d) => {
            (d.meta.title, d.meta.tags) = (form.title.clone(), tags);
            (d.prompt, d.reference) = (text(form, 0), text(form, 1));
        }
        Doc::Stack(d) => {
            (d.meta.title, d.meta.tags) = (form.title.clone(), tags);
            single_line(&tr("ui-editor-val-field-desc"), &text(form, 0))?;
            (d.description, d.body) = (text(form, 0), text(form, 1));
        }
        Doc::Diary(d) => {
            (d.meta.title, d.meta.tags, d.body) = (form.title.clone(), tags, text(form, 0));
        }
    }
    let out = if matches!(out, Doc::Card(_) | Doc::Question(_)) {
        studyfrog_md::hint::with_hint(&out, &text(form, 2)) // STORY-0326: the hint area is the third
    } else {
        out
    };
    let out = with_extra(&out, "priority", form.priority.map(priority_name));
    let out = with_extra(&out, "difficulty", form.difficulty.map(difficulty_name));
    let out = with_references(&out, &form.referenced_by);
    let color = form.color.as_deref().and_then(color_front_matter);
    let out = if form.color == color_of(doc) {
        out // a hand-written `green` stays as it is
    } else {
        with_extra(&out, COLOR_FIELD, color.as_deref())
    };
    let out = if form.occlusion == studyfrog_md::occlusion::occlusion_of(doc) {
        out
    } else {
        studyfrog_md::occlusion::with_occlusion(&out, form.occlusion.as_ref())
    };
    let out = if form.status == status_of(doc) {
        out
    } else {
        with_status(&out, form.status)
    };
    let out = if matches!(out, Doc::Question(_)) {
        let stated =
            (form.answer_type != AnswerType::Open).then(|| answer_type_name(form.answer_type));
        with_extra(&out, "answer_type", stated)
    } else {
        out
    };
    let out = studyfrog_md::comments::with_comments(&out, &form.comments);
    if !matches!(out, Doc::Stack(_)) {
        return Ok(out);
    }
    Ok(with_extra_names(&out, "subjects", &form.subjects))
}
