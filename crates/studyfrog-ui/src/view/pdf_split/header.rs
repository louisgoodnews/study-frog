//! The header row of the embedded PDF pane: the title, the page buttons, the jump to the highlight,
//! and the buttons that set the split ratio or close the split.
use eframe::egui;

use crate::model::ui_language::{label, label_args};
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
    let lang = &state.lang;
    let (prev_sym, next_sym, close_sym) = ("◀", "▶", "✕");
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(&view.title).strong().color(p.accent));
        ui.separator();
        if ui
            .small_button(prev_sym)
            .on_hover_text(label(lang, "ui-pdf-split-prev-hint"))
            .clicked()
        {
            out.push(Msg::Pdf(PdfMsg::Previous));
        }
        let page = (view.page + 1).to_string();
        let total = pages.max(1).to_string();
        ui.label(label_args(
            lang,
            "ui-pdf-split-page-frac",
            &[("page", &page), ("total", &total)],
        ));
        if ui
            .small_button(next_sym)
            .on_hover_text(label(lang, "ui-pdf-split-next-hint"))
            .clicked()
        {
            out.push(Msg::Pdf(PdfMsg::Next));
        }
        if let Some(anchor) = &state.split_pdf.anchor {
            let target_p = (anchor.page.saturating_sub(1)) as usize;
            let anchor_page = anchor.page.to_string();
            if view.page != target_p
                && ui
                    .small_button(label_args(
                        lang,
                        "ui-pdf-split-anchor-btn",
                        &[("page", &anchor_page)],
                    ))
                    .on_hover_text(label(lang, "ui-pdf-split-jump-hint"))
                    .clicked()
            {
                out.push(Msg::Pdf(PdfMsg::GoTo(target_p)));
            }
        }
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if ui
                .small_button(close_sym)
                .on_hover_text(label(lang, "ui-pdf-split-close-hint"))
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
