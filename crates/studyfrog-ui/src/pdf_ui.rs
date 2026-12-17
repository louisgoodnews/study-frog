//! The PDF viewer: opening a file, turning pages, zooming, searching, selecting. Pure.
//! The state changes are applied in place in `pdf_ui/apply.rs`; the messages that call other modules stay here.

use crate::effect::Effect;
use crate::pdf_types::{PdfEffect, PdfMsg, PdfView, ZOOM_STEPS, Zoom};
use crate::state::{Notice, NoticeKind, Screen, State};

mod apply;
pub mod ink;
pub mod ink_types;
pub mod review;
pub mod review_types;

/// Returns the file name of a path without its folders and its extension.
fn stem(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.').map_or(name, |(s, _)| s).to_owned()
}

/// Replaces the open PDF's view.
pub(crate) fn set_view(state: &mut State, view: PdfView) {
    state.pdf = Some(Box::new(view));
}

/// Shows `text` as the error notice. Returns no effects.
pub(crate) fn fail(state: &mut State, text: String) -> Vec<Effect> {
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text,
    });
    Vec::new()
}

/// Open a PDF file in the viewer.
pub fn open(state: &mut State, path: String, page: usize) -> Vec<Effect> {
    let mut effects = crate::nav::navigate_in_place(state, Screen::Pdf);
    if state.screen != Screen::Pdf {
        return effects;
    }
    let view = PdfView {
        mark_to_delete: None,
        title: stem(&path),
        path: path.clone(),
        page,
        color: "yellow".to_owned(),
        ..PdfView::default()
    };
    effects.push(Effect::Pdf(PdfEffect::Open(path)));
    set_view(state, view);
    effects
}

/// Returns the number of pages of the open PDF, or zero when its details are not loaded.
fn page_count(view: &PdfView) -> usize {
    view.info.as_ref().map_or(0, |i| i.page_count)
}

/// Shows the page `page` (clamped to the document), asking for its text.
pub(crate) fn go_to(state: &mut State, page: usize) -> Vec<Effect> {
    let Some(view) = state.pdf.clone() else {
        return Vec::new();
    };
    let last = page_count(&view).saturating_sub(1);
    let page = page.min(last);
    if page_count(&view) == 0 || page == view.page && view.text.is_some() {
        return Vec::new();
    }
    let ask = Effect::Pdf(PdfEffect::Text {
        path: view.path.clone(),
        page,
    });
    set_view(
        state,
        PdfView {
            page,
            text: None,
            selection: Vec::new(),
            ..*view
        },
    );
    vec![ask]
}

/// Returns the next zoom percentage up or down from the current zoom, treating the fit modes as 100 percent.
pub(crate) fn zoom_step(view: &PdfView, up: bool) -> Zoom {
    let now = match view.zoom {
        Zoom::Percent(p) => p,
        Zoom::FitWidth | Zoom::FitPage => 100,
    };
    let next = if up {
        ZOOM_STEPS.iter().copied().find(|s| *s > now)
    } else {
        ZOOM_STEPS.iter().rev().copied().find(|s| *s < now)
    };
    Zoom::Percent(next.unwrap_or(now))
}

/// Handle the viewer's messages. The opening, closing, split and the sub-module calls are made here; the rest are
/// applied in place.
pub fn update(state: &mut State, msg: PdfMsg) -> Vec<Effect> {
    match msg {
        PdfMsg::Open(path, p) => open(state, path, p),
        PdfMsg::Close => {
            state.pdf = None;
            crate::nav::navigate_in_place(state, Screen::Library)
        }
        m => apply::apply(state, m),
    }
}
