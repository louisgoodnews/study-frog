//! The jump button of a card that came from a PDF crop, and the plain source link for any other
//! PDF source. Both push a message that opens the PDF beside the card.
use eframe::egui;

use crate::msg::Msg;
use crate::pdf_types::PdfMsg;

/// Render contextual PDF jump button if `source` is a valid PDF crop anchor URI.
pub fn jump_button(source: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) -> bool {
    let Some(anchor) = studyfrog_pdf::crop::parse_pdf_crop_uri(source) else {
        return false;
    };
    let p = crate::theme::palette_of(ui);
    let label = format!("📖 Jump to PDF (p. {})", anchor.page);
    let btn = egui::Button::new(egui::RichText::new(label).color(p.accent).strong())
        .stroke(egui::Stroke::new(1.0, p.accent));
    if ui
        .add(btn)
        .on_hover_text("Shows the source of this card in the PDF beside it.")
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
        ui.label(format!("Source: {source}"));
        return;
    }
    let label = page.map_or("Source".to_owned(), |p| format!("Source, page {}", p + 1));
    if ui
        .small_button(label)
        .on_hover_text("Opens the source of this card in the PDF.")
        .clicked()
    {
        out.push(Msg::Pdf(PdfMsg::Open(path.to_owned(), page.unwrap_or(0))));
    }
}
