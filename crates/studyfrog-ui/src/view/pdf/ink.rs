//! The write mode of the viewer: the row of buttons that turns it on, and the drag or click on the page
//! that writes or erases while it is on.

use eframe::egui::{self, Rect, Response};

use crate::msg::Msg;
use crate::pdf_types::{PdfMsg, PdfView};
use crate::pdf_ui::ink;
use crate::pdf_ui::ink_types::{InkMode, InkMsg};
use crate::pdf_ui::review_types::ReviewMsg;
use crate::view::pdf::write_touch;

/// Pushes an ink message, wrapped as a PDF message, onto the output.
fn send(out: &mut Vec<Msg>, m: InkMsg) {
    out.push(Msg::Pdf(PdfMsg::Ink(m)));
}

/// The buttons of the write mode: Write, Erase, Undo and Clear page.
pub fn bar(view: &PdfView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Ink");
        let write = egui::Button::selectable(view.ink_mode == InkMode::Write, "Write");
        if ui
            .add(write)
            .on_hover_text(
                "Then drag with a mouse or pen on the page. Word selection is off while writing.",
            )
            .clicked()
        {
            send(out, InkMsg::SetMode(InkMode::Write));
        }
        let erase = egui::Button::selectable(view.ink_mode == InkMode::Erase, "Erase");
        if ui
            .add(erase)
            .on_hover_text("Then click a stroke to remove it.")
            .clicked()
        {
            send(out, InkMsg::SetMode(InkMode::Erase));
        }
        let here = view.ink.iter().any(|s| s.page == view.page);
        if ui
            .add_enabled(here, egui::Button::new("Undo"))
            .on_hover_text("Removes the last stroke on this page.")
            .clicked()
        {
            send(out, InkMsg::Undo);
        }
        if ui
            .add_enabled(here, egui::Button::new("Clear page"))
            .on_hover_text("Removes every stroke on this page.")
            .clicked()
        {
            send(out, InkMsg::ClearPage);
        }
        if ui
            .add_enabled(here, egui::Button::new("Convert page"))
            .on_hover_text(
                "Opens a review: type the text of this page's handwriting, then Save makes a note.",
            )
            .clicked()
        {
            out.push(Msg::Pdf(PdfMsg::Review(ReviewMsg::Open)));
        }
    });
}

/// Reads the pointer over the page while the write mode is on. Positions become points from the top
/// left of the page, so a stroke keeps its place at any zoom.
pub fn input(view: &PdfView, response: &Response, rect: Rect, logical: f32, out: &mut Vec<Msg>) {
    let origin = (rect.min.x, rect.min.y);
    let to_page = |p: eframe::egui::Pos2| ink::to_page((p.x, p.y), origin, logical);
    let at = response.interact_pointer_pos().map(to_page);
    match view.ink_mode {
        InkMode::Off => {}
        InkMode::Write => {
            let ctx = &response.ctx;
            if response.drag_started() {
                write_touch::set_closed(ctx, false);
                let press = ctx.input(|i| i.pointer.press_origin());
                if let Some((x, y)) = press.map(to_page) {
                    send(out, InkMsg::Point(x, y));
                }
            }
            // A second finger ends the stroke being drawn; the drag adds no point after it (STORY-0266).
            if write_touch::second_finger(ctx) && !write_touch::closed(ctx) {
                write_touch::set_closed(ctx, true);
                send(out, InkMsg::FinishBy(write_touch::press_kind(ctx)));
            }
            if let Some((x, y)) = at.filter(|_| response.dragged() && !write_touch::closed(ctx)) {
                send(out, InkMsg::Point(x, y));
            }
            if response.drag_stopped() {
                send(out, InkMsg::FinishBy(write_touch::press_kind(ctx)));
                write_touch::set_closed(ctx, false);
            }
        }
        InkMode::Erase => {
            if let Some((x, y)) = at.filter(|_| response.clicked()) {
                send(out, InkMsg::Erase(x, y));
            }
        }
    }
}
