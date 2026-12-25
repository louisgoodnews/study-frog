//! The write mode of the viewer: the row of buttons that turns it on, and the drag or click on the page
//! that writes or erases while it is on.

use eframe::egui::{self, Rect, Response};

use crate::model::ui_language::{LangState, label};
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

/// The buttons of the write mode: Write, Erase, Select, Undo, Clear page, Convert page, and Convert selection.
pub fn bar(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(label(lang, "ui-pdf-ink-label"));
        let write = egui::Button::selectable(
            view.ink_mode == InkMode::Write,
            label(lang, "ui-pdf-ink-write"),
        );
        if ui
            .add(write)
            .on_hover_text(label(lang, "ui-pdf-ink-write-hint"))
            .clicked()
        {
            send(out, InkMsg::SetMode(InkMode::Write));
        }
        let erase = egui::Button::selectable(
            view.ink_mode == InkMode::Erase,
            label(lang, "ui-pdf-ink-erase"),
        );
        if ui
            .add(erase)
            .on_hover_text(label(lang, "ui-pdf-ink-erase-hint"))
            .clicked()
        {
            send(out, InkMsg::SetMode(InkMode::Erase));
        }
        let select = egui::Button::selectable(
            view.ink_mode == InkMode::Select,
            label(lang, "pdf-ink-select"),
        );
        if ui
            .add(select)
            .on_hover_text(label(lang, "pdf-ink-select-hint"))
            .clicked()
        {
            send(out, InkMsg::SetMode(InkMode::Select));
        }
        let here = view.ink.iter().any(|s| s.page == view.page);
        let has_selected = view
            .selected_strokes
            .iter()
            .any(|id| view.ink.iter().any(|s| s.id == *id && s.page == view.page));
        if ui
            .add_enabled(here, egui::Button::new(label(lang, "ui-pdf-ink-undo")))
            .on_hover_text(label(lang, "ui-pdf-ink-undo-hint"))
            .clicked()
        {
            send(out, InkMsg::Undo);
        }
        if ui
            .add_enabled(here, egui::Button::new(label(lang, "ui-pdf-ink-clear")))
            .on_hover_text(label(lang, "ui-pdf-ink-clear-hint"))
            .clicked()
        {
            send(out, InkMsg::ClearPage);
        }
        if ui
            .add_enabled(
                here,
                egui::Button::new(label(lang, "ui-pdf-ink-convert-page")),
            )
            .on_hover_text(label(lang, "ui-pdf-ink-convert-page-hint"))
            .clicked()
        {
            out.push(Msg::Pdf(PdfMsg::Review(ReviewMsg::Open)));
        }
        if ui
            .add_enabled(
                has_selected,
                egui::Button::new(label(lang, "pdf-ink-convert-selection")),
            )
            .on_hover_text(label(lang, "pdf-ink-convert-selection-hint"))
            .clicked()
        {
            out.push(Msg::Pdf(PdfMsg::Review(ReviewMsg::OpenSelection)));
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
        InkMode::Select => {}
    }
}
