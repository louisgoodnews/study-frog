//! The header row of the embedded PDF pane: the title, the page buttons, the jump to the highlight,
//! and the buttons that set the split ratio or close the split.
use eframe::egui;

use crate::msg::Msg;
use crate::pdf_types::{PdfMsg, PdfView};
use crate::state::State;

/// Draw the header row of the embedded pane: title, page controls, highlight jump and split controls.
pub(super) fn draw_split_header(
    state: &State,
    view: &PdfView,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let pages = view.info.as_ref().map_or(0, |i| i.page_count);
    let p = crate::theme::palette_of(ui);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(&view.title).strong().color(p.accent));
        ui.separator();
        if ui
            .small_button("◀")
            .on_hover_text("Previous page")
            .clicked()
        {
            out.push(Msg::Pdf(PdfMsg::Previous));
        }
        ui.label(format!("p. {} / {}", view.page + 1, pages.max(1)));
        if ui.small_button("▶").on_hover_text("Next page").clicked() {
            out.push(Msg::Pdf(PdfMsg::Next));
        }
        if let Some(anchor) = &state.split_pdf.anchor {
            let target_p = (anchor.page.saturating_sub(1)) as usize;
            if view.page != target_p
                && ui
                    .small_button(format!("📍 p. {}", anchor.page))
                    .on_hover_text("Jump to highlight")
                    .clicked()
            {
                out.push(Msg::Pdf(PdfMsg::GoTo(target_p)));
            }
        }
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if ui
                .small_button("✕")
                .on_hover_text("Close split view (Alt+W)")
                .clicked()
            {
                out.push(Msg::Pdf(PdfMsg::CloseSplit));
            }
            if ui
                .selectable_label(state.split_pdf.split_ratio >= 0.65, "70%")
                .clicked()
            {
                out.push(Msg::Pdf(PdfMsg::SetSplitRatio(0.7)));
            }
            if ui
                .selectable_label((state.split_pdf.split_ratio - 0.5).abs() < 0.1, "50%")
                .clicked()
            {
                out.push(Msg::Pdf(PdfMsg::SetSplitRatio(0.5)));
            }
            if ui
                .selectable_label(state.split_pdf.split_ratio <= 0.35, "30%")
                .clicked()
            {
                out.push(Msg::Pdf(PdfMsg::SetSplitRatio(0.3)));
            }
        });
    });
}
