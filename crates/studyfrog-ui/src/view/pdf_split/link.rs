//! The jump button of a card that came from a PDF crop, and the plain source link for any other
//! PDF source. Both push a message that opens the PDF beside the card.
use eframe::egui;

use crate::msg::Msg;
use crate::pdf_types::PdfMsg;
use crate::view::image::placeholder;

/// Render contextual PDF jump button if `source` is a valid PDF crop anchor URI.
pub fn jump_button(source: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) -> bool {
    let Some(anchor) = studyfrog_pdf::crop::parse_pdf_crop_uri(source) else {
        return false;
    };
    let p = crate::theme::palette_of(ui);
    let page = anchor.page.to_string();
    let label_text = placeholder("ui-pdf-split-jump-btn", &[("page", &page)]);
    let btn = egui::Button::new(egui::RichText::new(label_text).color(p.accent).strong())
        .stroke(egui::Stroke::new(1.0, p.accent));
    if ui
        .add(btn)
        .on_hover_text(placeholder("ui-pdf-split-jump-btn-hint", &[]))
        .clicked()
    {
        out.push(Msg::Pdf(PdfMsg::OpenCrop(anchor)));
    }
    true
}

/// Renders a contextual PDF Jump button or fallback source link.
pub fn source_link(source: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if jump_button(source, ui, out) {
        return;
    }
    let (path, page) = studyfrog_store::pdf_notes::split_source(source);
    if !path.to_lowercase().ends_with(".pdf") {
        ui.label(placeholder(
            "ui-pdf-split-source-other",
            &[("source", source)],
        ));
        return;
    }
    let label_text = page.map_or_else(
        || placeholder("ui-pdf-split-source", &[]),
        |p| {
            let page_num = (p + 1).to_string();
            placeholder("ui-pdf-split-source-page", &[("page", &page_num)])
        },
    );
    if ui
        .small_button(label_text)
        .on_hover_text(placeholder("ui-pdf-split-source-hint", &[]))
        .clicked()
    {
        out.push(Msg::Pdf(PdfMsg::Open(path.to_owned(), page.unwrap_or(0))));
    }
}
