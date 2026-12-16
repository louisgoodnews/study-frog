//! The links of the page: an outline around each one, and the click that follows it.
use eframe::egui::{self, Rect};

use super::rect_of;
use crate::msg::Msg;
use crate::pdf_link_types::LinkMsg;
use crate::pdf_types::{PdfMsg, PdfView};
use crate::theme::palette_of;

/// Outline every link of the page.
pub fn paint_links(view: &PdfView, ui: &egui::Ui, page: Rect, logical: f32) {
    let Some(text) = &view.text else { return };
    let stroke = egui::Stroke::new(1.0, palette_of(ui).accent);
    for l in &text.links {
        ui.painter().rect_stroke(
            rect_of(l, page, logical),
            2.0,
            stroke,
            egui::StrokeKind::Outside,
        );
    }
}

/// A click on a link is a request to follow it; true when the click was on one.
pub fn click_link(
    view: &PdfView,
    response: &egui::Response,
    page: Rect,
    logical: f32,
    out: &mut Vec<Msg>,
) -> bool {
    let Some(text) = &view.text else { return false };
    let Some(at) = response.hover_pos() else {
        return false;
    };
    let Some(link) = text
        .links
        .iter()
        .find(|l| rect_of(l, page, logical).contains(at))
    else {
        return false;
    };
    response.ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    if response.clicked() {
        out.push(Msg::Pdf(PdfMsg::Link(LinkMsg::Click(link.target.clone()))));
    }
    true
}
