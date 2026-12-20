//! The review of converted handwriting: open, edit, save, cancel. Pure; the write happens on the worker. Works on the
//! state in place.

use studyfrog_slm::recogniser::RecogniseError;

use crate::effect::Effect;
use crate::pdf_types::PdfEffect;
use crate::pdf_ui::fail;
use crate::pdf_ui::review_types::{Reading, Review, ReviewJob, ReviewMade, ReviewMsg, reading_of};
use crate::state::{Notice, NoticeKind, State};

/// Opens handwriting review for the current page when it has ink, or shows that there is nothing to convert. The
/// page is read by the model in the same step; the review shows the reading as it arrives.
fn open(state: &mut State) -> Vec<Effect> {
    let Some(view) = state.pdf.as_ref() else {
        return Vec::new();
    };
    let page = view.page;
    if !view.ink.iter().any(|s| s.page == page) {
        return fail(state, "This page has no handwriting to convert.".to_owned());
    }
    let strokes = view.ink.clone();
    if let Some(v) = state.pdf.as_mut() {
        v.review = Some(Review {
            page,
            text: String::new(),
            busy: false,
            reading: Reading::Busy,
        });
    }
    vec![Effect::Pdf(PdfEffect::Recognise { page, strokes })]
}

/// Shows the outcome of reading the page. The read text fills the review only when nothing is typed yet, so the
/// person's text is never replaced. A missing or unapproved model is said, and the text is typed by hand (DEC-0090).
fn recognised(state: &mut State, result: Result<String, RecogniseError>) -> Vec<Effect> {
    let Some(r) = state.pdf.as_mut().and_then(|v| v.review.as_mut()) else {
        return Vec::new();
    };
    r.reading = match result {
        Ok(text) if text.trim().is_empty() => Reading::Blank,
        Ok(_) if !r.text.trim().is_empty() => Reading::Kept,
        Ok(text) => {
            r.text = text;
            Reading::Read
        }
        Err(e) => reading_of(&e),
    };
    Vec::new()
}

/// Stores the text typed into the open handwriting review.
fn text(state: &mut State, t: String) -> Vec<Effect> {
    if let Some(r) = state.pdf.as_mut().and_then(|v| v.review.as_mut()) {
        r.text = t;
    }
    Vec::new()
}

/// Checks the stack and text of the review, then starts saving it as a note from the handwriting.
fn save(state: &mut State) -> Vec<Effect> {
    let Some(view) = state.pdf.as_ref() else {
        return Vec::new();
    };
    let Some(review) = view.review.clone() else {
        return Vec::new();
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
        text: review.text,
        folder: view.extract.folder.clone(),
    };
    if let Some(r) = state.pdf.as_mut().and_then(|v| v.review.as_mut()) {
        r.busy = true;
    }
    vec![Effect::Pdf(PdfEffect::SaveInkNote(job))]
}

/// Handles the outcome of saving handwriting: on success it closes the review and asks for sourced items, on failure it keeps the text and shows the error.
fn saved(state: &mut State, result: ReviewMade) -> Vec<Effect> {
    let Some(path) = state.pdf.as_ref().map(|v| v.path.clone()) else {
        return Vec::new();
    };
    match result {
        Ok(done) => {
            let (info, made) = *done;
            if let Some(v) = state.pdf.as_mut() {
                v.review = None;
            }
            state.vault = Some(info);
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: format!("Made {made}."),
            });
            vec![crate::pdf_extract_ui::ask_sourced(&path)]
        }
        Err(e) => {
            if let Some(r) = state.pdf.as_mut().and_then(|v| v.review.as_mut()) {
                r.busy = false;
            }
            fail(
                state,
                format!(
                    "The note could not be saved: {e}. Your text is kept; press Save to try again."
                ),
            )
        }
    }
}

/// Closes the review of the open PDF by clearing it.
fn cancel(state: &mut State) -> Vec<Effect> {
    if let Some(v) = state.pdf.as_mut() {
        v.review = None;
    }
    Vec::new()
}

/// Applies one review message to the state in place and returns its effects.
pub(crate) fn apply(state: &mut State, msg: ReviewMsg) -> Vec<Effect> {
    match msg {
        ReviewMsg::Open => open(state),
        ReviewMsg::Text(t) => text(state, t),
        ReviewMsg::Save => save(state),
        ReviewMsg::Cancel => cancel(state),
        ReviewMsg::Saved(r) => saved(state, r),
        ReviewMsg::Recognised(r) => recognised(state, r),
    }
}
