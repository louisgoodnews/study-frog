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

fn stem(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.').map_or(name, |(s, _)| s).to_owned()
}

/// Replaces the open PDF's view.
pub(crate) fn set_view(state: &mut State, view: PdfView) {
    state.pdf = Some(view);
}

/// Shows `text` as the error notice. Returns no effects.
pub(crate) fn fail(state: &mut State, text: String) -> Vec<Effect> {
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text,
    });
    Vec::new()
}

/// By-value forms for the viewer modules not yet applied in place (they import these names).
pub(crate) fn with(state: State, view: PdfView) -> State {
    State {
        pdf: Some(view),
        ..state
    }
}

pub(crate) fn fail_value(state: State, text: String) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = fail(&mut state, text);
    (state, fx)
}

pub(crate) fn go_to_value(state: State, page: usize) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = go_to(&mut state, page);
    (state, fx)
}

/// Open a PDF file in the viewer.
pub fn open(state: State, path: String, page: usize) -> (State, Vec<Effect>) {
    let (mut state, mut effects) = crate::nav::navigate(state, Screen::Pdf);
    if state.screen != Screen::Pdf {
        return (state, effects);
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
    set_view(&mut state, view);
    (state, effects)
}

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
            ..view
        },
    );
    vec![ask]
}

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

/// Handle the viewer's messages. The opening, closing, split and the sub-module calls go by value here; the rest are
/// applied in place.
pub fn update(state: State, msg: PdfMsg) -> (State, Vec<Effect>) {
    match msg {
        PdfMsg::Open(path, p) => open(state, path, p),
        PdfMsg::Close => crate::nav::navigate(State { pdf: None, ..state }, Screen::Library),
        PdfMsg::OpenCrop(a) => crate::pdf_split_ui::open_crop(state, a),
        PdfMsg::CloseSplit => crate::pdf_split_ui::close_split(state),
        PdfMsg::SetSplitRatio(r) => crate::pdf_split_ui::set_split_ratio(state, r),
        PdfMsg::Link(m) => crate::pdf_link_ui::update(state, m),
        PdfMsg::Library(m) => crate::pdf_library_ui::update(state, m),
        PdfMsg::Draft(m) => crate::pdf_draft_ui::update(state, m),
        PdfMsg::Review(m) => crate::pdf_ui::review::update(state, m),
        PdfMsg::Extract(m) => crate::pdf_extract_ui::update(state, m),
        PdfMsg::Arrange(m) => crate::pdf_arrange_ui::update(state, m),
        PdfMsg::Marks(m) => crate::pdf_marks_ui::update(state, m),
        PdfMsg::Ink(m) => crate::pdf_ui::ink::update(state, m),
        PdfMsg::Export(m) => crate::pdf_export_ui::update(state, m),
        m => {
            let mut state = state;
            let fx = apply::apply(&mut state, m);
            (state, fx)
        }
    }
}
