//! The question that comes before a link in the PDF is opened in the browser.

use eframe::egui;

use crate::msg::Msg;
use crate::pdf_link_types::LinkMsg;
use crate::pdf_types::{PdfMsg, PdfView};

/// The question that comes before a web address is opened.
pub(super) fn link_question(view: &PdfView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(url) = &view.pending_link else {
        return;
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(format!("This PDF links to {url}. Open it in your browser?"));
        if ui
            .button("Open")
            .on_hover_text("Opens the link in your browser.")
            .clicked()
        {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            out.push(Msg::Pdf(PdfMsg::Link(LinkMsg::Approve)));
        }
        if ui
            .button("Do not open")
            .on_hover_text("Closes without opening the file.")
            .clicked()
        {
            out.push(Msg::Pdf(PdfMsg::Link(LinkMsg::Dismiss)));
        }
    });
}
