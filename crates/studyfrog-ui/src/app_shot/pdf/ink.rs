//! Drawing the `pdf-ink:` stroke and the `pdf-review:` review for `--screenshot`.

use super::setup;
use crate::effect::Effect;
use crate::model::{Model, apply};
use crate::msg::Msg;
use crate::pdf_types::PdfMsg;
use crate::pdf_ui::ink_types::{InkMode, InkMsg};
use crate::pdf_ui::review_types::ReviewMsg;

/// The stroke `pdf-ink:` draws, in points from the page's top left (a wave across the upper part).
const SHOT_STROKE: [(f32, f32); 6] = [
    (90.0, 170.0),
    (130.0, 120.0),
    (170.0, 170.0),
    (210.0, 120.0),
    (250.0, 170.0),
    (290.0, 120.0),
];

/// Open the viewer as `pdf-ink:<path>[@<zoom>]` asks: the `pdf:` name, then write mode.
pub fn ink_setup(model: &mut Model, name: &str) -> Option<Vec<Effect>> {
    let rest = name
        .strip_prefix("pdf-ink:")
        .or_else(|| name.strip_prefix("pdf-review:"))?;
    setup(model, &format!("pdf:{rest}"))
}

/// Draw the `pdf-ink:` stroke with the pointer messages a drag sends, once the page's text has arrived
/// (the strokes of the file arrive with it, so they cannot replace the new one). Empty afterwards.
pub fn ink_draw(model: &mut Model, name: &str) -> Vec<Effect> {
    if !(name.starts_with("pdf-ink:") || name.starts_with("pdf-review:")) {
        return Vec::new();
    }
    let (ready, writing) = match model.state.pdf.as_ref() {
        Some(v) if v.text.is_some() && !v.ink.iter().any(|s| s.page == v.page) => {
            (true, v.ink_mode == InkMode::Write)
        }
        _ => (false, false),
    };
    if !ready {
        return Vec::new();
    }
    let ink = |m: InkMsg| Msg::Pdf(PdfMsg::Ink(m));
    let mut fx = Vec::new();
    if !writing {
        fx.extend(apply(model, ink(InkMsg::SetMode(InkMode::Write))));
    }
    for (x, y) in SHOT_STROKE {
        fx.extend(apply(model, ink(InkMsg::Point(x, y))));
    }
    fx.extend(apply(model, ink(InkMsg::Finish)));
    fx
}

/// The text the `pdf-review:` screen types into the review (German and English, as a sample).
const SHOT_REVIEW: &str =
    "Die Zelle teilt sich in zwei Tochterzellen.\n\nCell division makes two daughter cells.";

/// Open the review of the page's handwriting once the `pdf-review:` stroke is drawn, with sample text.
pub fn review_open(model: &mut Model, name: &str) -> Vec<Effect> {
    if name.strip_prefix("pdf-review:").is_none() {
        return Vec::new();
    }
    let ready = model
        .state
        .pdf
        .as_ref()
        .is_some_and(|v| v.review.is_none() && v.ink.iter().any(|s| s.page == v.page));
    if !ready {
        return Vec::new();
    }
    let review = |m| Msg::Pdf(PdfMsg::Review(m));
    let mut fx = apply(model, review(ReviewMsg::Open));
    fx.extend(apply(
        model,
        review(ReviewMsg::Text(SHOT_REVIEW.to_owned())),
    ));
    fx
}
