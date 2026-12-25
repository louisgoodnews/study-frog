//! Rearranging pages into a new file: a grid of the pages to turn, move and drop, and the form that writes it.

mod actions;
mod cell;
mod form;

use eframe::egui::{self, ScrollArea};

use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::pdf_arrange_types::{Arrange, ArrangeMsg};
use crate::pdf_types::{PdfMsg, PdfView};

use self::actions::actions;
use self::cell::cell;
use self::form::form;

/// Queues an arrange message for the update loop.
fn send(out: &mut Vec<Msg>, m: ArrangeMsg) {
    out.push(Msg::Pdf(PdfMsg::Arrange(m)));
}

/// Draw the rearranging page of the PDF screen.
pub fn draw(view: &PdfView, a: &Arrange, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.heading(label(lang, "ui-pdf-arrange-heading"));
    ui.weak(label(lang, "ui-pdf-arrange-intro"));
    actions(a, lang, ui, out);
    ScrollArea::vertical()
        .id_salt("pdf-arrange-scroll")
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for at in 0..a.plan.len() {
                    cell(view, a, at, ui, out);
                }
            });
            ui.separator();
            form(a, lang, ui, out);
        });
}
