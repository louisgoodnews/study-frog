//! The question that comes before a link in the PDF is opened in the browser.

use eframe::egui;

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::pdf_link_types::LinkMsg;
use crate::pdf_types::{PdfMsg, PdfView};

/// The question that comes before a web address is opened.
pub(super) fn link_question(
    view: &PdfView,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let Some(url) = &view.pending_link else {
        return;
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(label_args(lang, "ui-pdf-link-ask", &[("url", url)]));
        if ui
            .button(label(lang, "ui-pdf-link-open"))
            .on_hover_text(label(lang, "ui-pdf-link-open-hint"))
            .clicked()
        {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            out.push(Msg::Pdf(PdfMsg::Link(LinkMsg::Approve)));
        }
        if ui
            .button(label(lang, "ui-pdf-link-dismiss"))
            .on_hover_text(label(lang, "ui-pdf-link-dismiss-hint"))
            .clicked()
        {
            out.push(Msg::Pdf(PdfMsg::Link(LinkMsg::Dismiss)));
        }
    });
}
