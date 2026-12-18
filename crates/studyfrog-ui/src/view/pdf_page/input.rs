//! The pointer on the PDF page outside write mode: a click on a link or a place for a note, a
//! dragged rectangle for a snapshot, and a drag that selects words.

use eframe::egui::{self, Pos2, Rect};
use studyfrog_pdf::render::PageRect;

use crate::msg::Msg;
use crate::pdf_extract_types::ExtractMsg;
use crate::pdf_mark_types::MarkMsg;
use crate::pdf_select::words_in_rect;
use crate::pdf_types::{PdfMsg, PdfView};

/// Converts a drag between two screen points into a page rectangle in logical page units.
pub(super) fn page_rect_of(rect: Rect, a: Pos2, b: Pos2, logical: f32) -> PageRect {
    let (lo, hi) = (a.min(b), a.max(b));
    PageRect {
        x: (lo.x - rect.min.x) / logical,
        y: (lo.y - rect.min.y) / logical,
        width: (hi.x - lo.x) / logical,
        height: (hi.y - lo.y) / logical,
    }
}

/// Places a note at the clicked point when note placement is on, and reports whether it did.
pub(super) fn place(
    view: &PdfView,
    response: &egui::Response,
    rect: Rect,
    logical: f32,
    out: &mut Vec<Msg>,
) -> bool {
    let Some(at) = response
        .interact_pointer_pos()
        .filter(|_| view.placing_note && response.clicked())
    else {
        return false;
    };
    let p = (at - rect.min) / logical;
    out.push(Msg::Pdf(PdfMsg::Marks(MarkMsg::PlaceNote(p.x, p.y))));
    true
}

/// In snapshot mode a dragged rectangle is shown and, when let go, saved as a picture.
pub(super) fn snapshot(
    view: &PdfView,
    ui: &egui::Ui,
    response: &egui::Response,
    rect: Rect,
    logical: f32,
    out: &mut Vec<Msg>,
) -> bool {
    if !view.extract.snapshot_mode {
        return false;
    }
    let drag = response
        .interact_pointer_pos()
        .zip(ui.input(|i| i.pointer.press_origin()));
    let Some((now, start)) = drag.filter(|_| response.dragged() || response.drag_stopped()) else {
        return true;
    };
    let area = page_rect_of(rect, start, now, logical);
    ui.painter().rect_stroke(
        Rect::from_two_pos(start, now),
        0.0,
        ui.visuals().selection.stroke,
        egui::StrokeKind::Outside,
    );
    if response.drag_stopped() {
        out.push(Msg::Pdf(PdfMsg::Extract(ExtractMsg::Snapshot(area))));
    }
    true
}

/// Updates the selected words from a drag across the page, clearing the selection on a plain click.
pub(super) fn select(
    view: &PdfView,
    response: &egui::Response,
    rect: Rect,
    logical: f32,
    out: &mut Vec<Msg>,
) {
    let Some(text) = &view.text else { return };
    let drag = response
        .interact_pointer_pos()
        .zip(response.ctx.input(|i| i.pointer.press_origin()));
    let words = match (response.dragged() || response.drag_stopped(), drag) {
        (true, Some((now, start))) => {
            words_in_rect(&text.words, &page_rect_of(rect, start, now, logical))
        }
        _ if response.clicked() => Vec::new(),
        _ => return,
    };
    if words != view.selection {
        out.push(Msg::Pdf(PdfMsg::Select(words)));
    }
}
