//! The viewer's state changes, applied in place: pages, zoom, search, selection, the side panel, and the results of the
//! file being opened and scanned.

use crate::effect::Effect;
use crate::pdf_load;
use crate::pdf_types::{PdfEffect, PdfMsg, PdfView, Side};
use crate::pdf_ui::{go_to, set_view, zoom_step};
use crate::state::State;

/// Applies one viewer message to the state in place and returns its effects. The router sends only the messages
/// that do not call another module here.
pub(super) fn apply(state: &mut State, msg: PdfMsg) -> Vec<Effect> {
    let page = state.pdf.as_ref().map_or(0, |v| v.page);
    match msg {
        PdfMsg::Opened(path, result) => opened(state, path, result),
        PdfMsg::GoTo(p) => go_to(state, p),
        PdfMsg::Next => go_to(state, page + 1),
        PdfMsg::Previous => go_to(state, page.saturating_sub(1)),
        PdfMsg::ZoomIn | PdfMsg::ZoomOut => {
            let up = msg == PdfMsg::ZoomIn;
            if let Some(v) = state.pdf.as_mut() {
                v.zoom = zoom_step(v, up);
                v.mark_to_delete = None;
            }
            Vec::new()
        }
        PdfMsg::SetZoom(z) => {
            if let Some(v) = state.pdf.as_mut() {
                v.zoom = z;
            }
            Vec::new()
        }
        PdfMsg::Need(key) => pdf_load::need(state, key),
        PdfMsg::Used(keys) => crate::pdf_cache::used(state, keys),
        PdfMsg::Rendered(path, key, result) => pdf_load::rendered(state, path, key, result),
        PdfMsg::TextLoaded(path, p, result) => pdf_load::text_loaded(state, path, p, result),
        PdfMsg::Query(text) => pdf_load::query(state, text),
        PdfMsg::Found(path, q, result) => pdf_load::found(state, path, q, result),
        PdfMsg::NextHit => pdf_load::hit(state, true),
        PdfMsg::PreviousHit => pdf_load::hit(state, false),
        PdfMsg::Select(words) => {
            if let Some(v) = state.pdf.as_mut() {
                v.mark_to_delete = None;
                v.selection = words;
            }
            Vec::new()
        }
        PdfMsg::Scanned(path, r) => scanned(state, path, r),
        PdfMsg::Ink(m) => crate::pdf_ui::ink::apply::apply(state, m),
        PdfMsg::Review(m) => crate::pdf_ui::review::apply(state, m),
        PdfMsg::Library(m) => crate::pdf_library_ui::apply(state, m),
        PdfMsg::Export(m) => crate::pdf_export_ui::apply(state, m),
        PdfMsg::Arrange(m) => crate::pdf_arrange_ui::apply(state, m),
        PdfMsg::Link(m) => crate::pdf_link_ui::apply(state, m),
        PdfMsg::Draft(m) => crate::pdf_draft_ui::apply(state, m),
        PdfMsg::Extract(m) => crate::pdf_extract_ui::apply(state, m),
        PdfMsg::Marks(m) => crate::pdf_marks_ui::apply(state, m),
        PdfMsg::OpenCrop(a) => crate::pdf_split_ui::open_crop(state, a),
        PdfMsg::CloseSplit => crate::pdf_split_ui::close_split(state),
        PdfMsg::SetSplitRatio(r) => crate::pdf_split_ui::set_split_ratio(state, r),
        PdfMsg::ShowSide(side) => {
            if let Some(v) = state.pdf.as_mut() {
                v.side = side;
            }
            Vec::new()
        }
        _ => Vec::new(),
    }
}

/// The file's outline and page count are read: show the first page, or the one it was opened at.
fn opened(
    state: &mut State,
    path: String,
    result: Result<Box<studyfrog_pdf::doc::PdfInfo>, String>,
) -> Vec<Effect> {
    let Some(view) = state.pdf.clone().filter(|v| v.path == path) else {
        return Vec::new();
    };
    match result {
        Ok(info) => {
            let side = if info.outline.is_empty() {
                Side::Pages
            } else {
                Side::Outline
            };
            let title = info
                .title
                .clone()
                .filter(|t| !t.trim().is_empty())
                .unwrap_or(view.title.clone());
            let page = view.page.min(info.page_count.saturating_sub(1));
            let view_path = path.clone();
            let marks = Effect::Pdf(PdfEffect::LoadMarks(path.clone()));
            let ink = Effect::Pdf(PdfEffect::LoadInk(path.clone()));
            let sourced = crate::pdf_extract_ui::ask_sourced(&path);
            let ask = Effect::Pdf(PdfEffect::Text { path, page });
            set_view(
                state,
                PdfView {
                    mark_to_delete: None,
                    info: Some(*info),
                    title,
                    side,
                    page,
                    ..*view
                },
            );
            vec![
                ask,
                marks,
                ink,
                sourced,
                Effect::Pdf(PdfEffect::LoadScanned(view_path)),
            ]
        }
        Err(e) => {
            set_view(
                state,
                PdfView {
                    mark_to_delete: None,
                    error: Some(e),
                    ..*view
                },
            );
            Vec::new()
        }
    }
}

/// The scanned pages of the file are read. An unreadable index only means no note about scans is shown.
fn scanned(state: &mut State, path: String, result: Result<Vec<usize>, String>) -> Vec<Effect> {
    let Some(view) = state.pdf.clone().filter(|v| v.path == path) else {
        return Vec::new();
    };
    let scanned = result.unwrap_or_default();
    set_view(state, PdfView { scanned, ..*view });
    Vec::new()
}
