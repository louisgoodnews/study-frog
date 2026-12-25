//! Rearranging in the viewer: edit the plan, then write it as a new file. Pure; works on the state in place. The plan
//! edits are in `pdf_arrange_edit.rs`.

use studyfrog_pdf::edit::{Properties, parse_page_ranges};
use studyfrog_service::pdf_ops::SaveRequest;

use crate::effect::Effect;
use crate::model::ui_language::{label_args, label_count_args};
use crate::pdf_arrange_edit::edit;
use crate::pdf_arrange_plan::{added, start};
use crate::pdf_arrange_run::{finished, saved_text};
use crate::pdf_arrange_types::{Arrange, ArrangeMsg};
use crate::pdf_types::{PdfEffect, PdfView};
use crate::state::State;

/// Returns the document properties the user changed, or nothing when none of the title, author or subject changed.
fn properties(a: &Arrange, view: &PdfView) -> Option<Properties> {
    let info = view.info.as_ref()?;
    let original =
        [&info.title, &info.author, &info.subject].map(|o| o.clone().unwrap_or_default());
    let pick = |i: usize| (a.props[i] != original[i]).then(|| a.props[i].clone());
    let props = Properties {
        title: pick(0),
        author: pick(1),
        subject: pick(2),
    };
    (props.title.is_some() || props.author.is_some() || props.subject.is_some()).then_some(props)
}

/// Replaces the open file's arrange.
fn set_arrange(state: &mut State, arrange: Option<Arrange>) {
    if let Some(v) = state.pdf.as_mut() {
        v.arrange = arrange;
    }
}

/// The arrange that is running: busy, with no message and no delete to confirm.
fn busy(a: Arrange) -> Arrange {
    Arrange {
        confirm_delete: false,
        busy: true,
        message: None,
        ..a
    }
}

/// Starts saving a copy of the arranged PDF with its marks and changed properties, and marks the arrangement busy.
fn save(state: &mut State, a: Arrange) -> Vec<Effect> {
    let Some(view) = state.pdf.as_ref() else {
        return Vec::new();
    };
    let req = SaveRequest {
        sources: a.sources.clone(),
        plan: a.plan.clone(),
        out: a.name.trim().to_owned(),
        marks: if a.include_marks {
            view.marks.clone()
        } else {
            Vec::new()
        },
        props: properties(&a, view),
    };
    set_arrange(state, Some(busy(a)));
    vec![Effect::Pdf(PdfEffect::SaveCopy(req))]
}

/// Parses the page ranges and starts splitting the PDF, or shows the parse error on the arrangement.
fn split(state: &mut State, a: Arrange) -> Vec<Effect> {
    let Some(view) = state.pdf.as_ref() else {
        return Vec::new();
    };
    let count = view.info.as_ref().map_or(0, |i| i.page_count);
    let path = view.path.clone();
    match parse_page_ranges(&a.ranges, count) {
        Ok(ranges) => {
            set_arrange(state, Some(busy(a)));
            vec![Effect::Pdf(PdfEffect::Split { path, ranges })]
        }
        Err(e) => {
            set_arrange(
                state,
                Some(Arrange {
                    confirm_delete: false,
                    message: Some(e),
                    ..a
                }),
            );
            Vec::new()
        }
    }
}

/// Applies one arrange message to the state in place and returns its effects.
pub(crate) fn apply(state: &mut State, msg: ArrangeMsg) -> Vec<Effect> {
    let Some(view) = state.pdf.as_ref() else {
        return Vec::new();
    };
    let Some(current) = view.arrange.clone() else {
        let next = (msg == ArrangeMsg::Start).then(|| start(view));
        set_arrange(state, next);
        return Vec::new();
    };
    match msg {
        ArrangeMsg::Cancel => {
            if let Some(v) = state.pdf.as_mut() {
                v.mark_to_delete = None;
                v.arrange = None;
            }
            Vec::new()
        }
        ArrangeMsg::Save => save(state, current),
        ArrangeMsg::Split => split(state, current),
        ArrangeMsg::AddFile => vec![Effect::Pdf(PdfEffect::PickMerge)],
        ArrangeMsg::FileAdded(Ok(Some((path, pages)))) => {
            set_arrange(state, Some(added(&current, path, pages)));
            Vec::new()
        }
        ArrangeMsg::FileAdded(Ok(None)) => Vec::new(),
        ArrangeMsg::FileAdded(Err(e)) => {
            let msg = label_args(&state.lang, "ui-pdf-arrange-file-failed", &[("error", &e)]);
            finished(state, Err(msg))
        }
        ArrangeMsg::Saved(Ok(s)) => finished(state, Ok(saved_text(&s))),
        ArrangeMsg::Saved(Err(e)) => finished(state, Err(e)),
        ArrangeMsg::Splitted(Ok(names)) => {
            let joined = names.join(", ");
            let msg = label_count_args(
                &state.lang,
                "ui-pdf-arrange-splitted",
                "n",
                names.len(),
                &[("names", &joined)],
            );
            finished(state, Ok(msg))
        }
        ArrangeMsg::Splitted(Err(e)) => finished(state, Err(e)),
        other => {
            let next = edit(current.clone(), &other, view).or(Some(current));
            set_arrange(state, next);
            Vec::new()
        }
    }
}
