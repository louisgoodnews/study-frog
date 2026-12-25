//! Pointer input over the PDF page while an ink mode is active: delegates Write/Erase to `pdf::ink`
//! and drives marquee rectangle stroke selection when `InkMode::Select` is active.

use eframe::egui::{self, Pos2, Rect};

use crate::msg::Msg;
use crate::pdf_types::{PdfMsg, PdfView};
use crate::pdf_ui::ink;
use crate::pdf_ui::ink_types::{InkMode, InkMsg};
use crate::view::pdf::ink as pdf_ink;

/// Handles pointer input for the active ink mode on the page rectangle.
pub(super) fn handle_ink_input(
    view: &PdfView,
    ui: &egui::Ui,
    response: &egui::Response,
    rect: Rect,
    logical: f32,
    out: &mut Vec<Msg>,
) {
    if view.ink_mode != InkMode::Select {
        pdf_ink::input(view, response, rect, logical, out);
        return;
    }
    let origin = (rect.min.x, rect.min.y);
    let to_page = |p: Pos2| ink::to_page((p.x, p.y), origin, logical);
    let drag = response
        .interact_pointer_pos()
        .zip(ui.input(|i| i.pointer.press_origin()));
    if response.dragged()
        && let Some((now, start)) = drag
    {
        let (x0, y0) = to_page(start);
        let (x1, y1) = to_page(now);
        out.push(Msg::Pdf(PdfMsg::Ink(InkMsg::SelectPreview(Some([
            x0.min(x1),
            y0.min(y1),
            x0.max(x1),
            y0.max(y1),
        ])))));
    }
    if response.drag_stopped()
        && let Some((now, start)) = drag
    {
        let (x0, y0) = to_page(start);
        let (x1, y1) = to_page(now);
        out.push(Msg::Pdf(PdfMsg::Ink(InkMsg::SelectRect(x0, y0, x1, y1))));
    } else if response.clicked()
        && let Some((x, y)) = response.interact_pointer_pos().map(to_page)
    {
        out.push(Msg::Pdf(PdfMsg::Ink(InkMsg::SelectRect(x, y, x, y))));
    }
}
