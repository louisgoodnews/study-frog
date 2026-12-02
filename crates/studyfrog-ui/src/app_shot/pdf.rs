//! The PDF viewer for `--screenshot` (BUG-0010): `pdf:<vault path>[@<zoom>][+pages]` opens the
//! file at its first page; `<zoom>` is `fit-width`, `fit-page` or a percentage (`100` is the
//! original size), `+pages` opens the thumbnail list, `+outline` the outline.

use crate::effect::Effect;
use crate::model::{Model, apply};
use crate::msg::Msg;
use crate::pdf_types::{PdfMsg, Side, Zoom};
use crate::pdf_ui::ink_types::{InkMode, InkMsg};
use crate::pdf_ui::review_types::ReviewMsg;

/// What a `pdf:` screen name asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PdfShot {
    /// The vault-relative path of the file.
    pub path: String,
    /// How big the page is shown.
    pub zoom: Option<Zoom>,
    /// The side panel.
    pub side: Option<Side>,
}

fn zoom_named(word: &str) -> Option<Zoom> {
    match word {
        "fit-width" | "width" => Some(Zoom::FitWidth),
        "fit-page" | "page" | "fit-height" => Some(Zoom::FitPage),
        other => other
            .trim_end_matches('%')
            .parse()
            .ok()
            .map(|p: u32| Zoom::Percent(p.clamp(10, 800))),
    }
}

/// Read a `pdf:` screen name.
pub fn parse(name: &str) -> Option<PdfShot> {
    let rest = name.strip_prefix("pdf:")?;
    let mut parts = rest.split('+');
    let head = parts.next()?;
    let side = parts.fold(None, |side, flag| match flag {
        "pages" => Some(Side::Pages),
        "outline" => Some(Side::Outline),
        _ => side,
    });
    let (path, zoom) = match head.rsplit_once('@') {
        Some((p, z)) => (p, zoom_named(z)),
        None => (head, None),
    };
    (!path.is_empty()).then(|| PdfShot {
        path: path.to_owned(),
        zoom,
        side,
    })
}

/// Most frames the picture waits for the worker's renders (a debug build renders slowly).
const MOST_WAIT: u32 = 1200;

/// Whether the PDF viewer still waits for pictures, so the screenshot should wait too;
/// `waited` counts the frames already held back.
pub fn waiting(model: &Model, waited: u32) -> bool {
    let pending = model
        .state
        .pdf
        .as_ref()
        .is_some_and(|v| !v.requested.is_empty());
    pending && waited < MOST_WAIT
}

/// Open the viewer as `name` asks, if it is a `pdf:` name.
pub fn setup(model: &mut Model, name: &str) -> Option<Vec<Effect>> {
    let shot = parse(name)?;
    let mut fx = apply(model, Msg::Pdf(PdfMsg::Open(shot.path, 0)));
    if let Some(z) = shot.zoom {
        fx.extend(apply(model, Msg::Pdf(PdfMsg::SetZoom(z))));
    }
    if let Some(s) = shot.side {
        fx.extend(apply(model, Msg::Pdf(PdfMsg::ShowSide(s))));
    }
    Some(fx)
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_carry_the_path_the_zoom_and_the_side_panel() {
        let shot = parse("pdf:bio/small.pdf@fit-width+pages").unwrap();
        assert_eq!(shot.path, "bio/small.pdf");
        assert_eq!(shot.zoom, Some(Zoom::FitWidth));
        assert_eq!(shot.side, Some(Side::Pages));
        let plain = parse("pdf:a b/c.pdf").unwrap();
        assert_eq!((plain.zoom, plain.side), (None, None));
        assert_eq!(
            parse("pdf:x.pdf@150%").unwrap().zoom,
            Some(Zoom::Percent(150))
        );
        assert_eq!(
            parse("pdf:x.pdf@fit-page").unwrap().zoom,
            Some(Zoom::FitPage)
        );
        assert!(parse("pdf:").is_none());
        assert!(parse("library").is_none());
    }
}
