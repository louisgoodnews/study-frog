//! The review of converted handwriting: open, edit, save, cancel. Pure; the write happens on the worker.

use crate::effect::Effect;
use crate::pdf_types::{PdfEffect, PdfView};
use crate::pdf_ui::review_types::{Review, ReviewJob, ReviewMade, ReviewMsg};
use crate::pdf_ui::{fail_value as fail, with};
use crate::state::{Notice, NoticeKind, State};

fn open(state: State) -> (State, Vec<Effect>) {
    let Some(view) = state.pdf.clone() else {
        return (state, Vec::new());
    };
    if !view.ink.iter().any(|s| s.page == view.page) {
        return fail(state, "This page has no handwriting to convert.".to_owned());
    }
    let review = Some(Review {
        page: view.page,
        text: String::new(),
        busy: false,
    });
    (with(state, PdfView { review, ..view }), Vec::new())
}

fn text(state: State, t: String) -> (State, Vec<Effect>) {
    let view = state.pdf.clone().map(|v| PdfView {
        review: v.review.clone().map(|r| Review { text: t, ..r }),
        ..v
    });
    (State { pdf: view, ..state }, Vec::new())
}

fn save(state: State) -> (State, Vec<Effect>) {
    let Some(view) = state.pdf.clone() else {
        return (state, Vec::new());
    };
    let Some(review) = view.review.clone() else {
        return (state, Vec::new());
    };
    if view.extract.folder.is_empty() {
        return fail(state, "Choose the stack it goes into.".to_owned());
    }
    if review.text.trim().is_empty() {
        return fail(state, "Type the text of the handwriting first.".to_owned());
    }
    let job = ReviewJob {
        path: view.path.clone(),
        page: review.page,
        text: review.text.clone(),
        folder: view.extract.folder.clone(),
    };
    let review = Some(Review {
        busy: true,
        ..review
    });
    (
        with(state, PdfView { review, ..view }),
        vec![Effect::Pdf(PdfEffect::SaveInkNote(job))],
    )
}

fn saved(state: State, result: ReviewMade) -> (State, Vec<Effect>) {
    let Some(view) = state.pdf.clone() else {
        return (state, Vec::new());
    };
    match result {
        Ok(done) => {
            let (info, path) = *done;
            let notice = Some(Notice {
                kind: NoticeKind::Info,
                text: format!("Made {path}."),
            });
            let ask = crate::pdf_extract_ui::ask_sourced(&view.path);
            let next = with(
                state,
                PdfView {
                    review: None,
                    ..view
                },
            );
            (
                State {
                    vault: Some(info),
                    notice,
                    ..next
                },
                vec![ask],
            )
        }
        Err(e) => {
            let review = view.review.clone().map(|r| Review { busy: false, ..r });
            let (state, effects) = fail(
                state,
                format!(
                    "The note could not be saved: {e}. Your text is kept; press Save to try again."
                ),
            );
            (with(state, PdfView { review, ..view }), effects)
        }
    }
}

/// Handle the messages about the review.
pub fn update(state: State, msg: ReviewMsg) -> (State, Vec<Effect>) {
    match msg {
        ReviewMsg::Open => open(state),
        ReviewMsg::Text(t) => text(state, t),
        ReviewMsg::Save => save(state),
        ReviewMsg::Cancel => (
            State {
                pdf: state.pdf.clone().map(|v| PdfView { review: None, ..v }),
                ..state
            },
            Vec::new(),
        ),
        ReviewMsg::Saved(r) => saved(state, r),
    }
}
