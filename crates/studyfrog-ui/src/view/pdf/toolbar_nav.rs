//! The viewer's page controls and the zoom presets, kept out of `pdf.rs` to keep it readable.
use super::*;
use crate::model::ui_language::{LangState, label, label_args};
use crate::pdf_types::Zoom;
use crate::view::pdf_touch;

/// Draws the Previous and Next buttons, the page number field and the page count.
pub(super) fn navigation(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let pages = view.info.as_ref().map_or(0, |i| i.page_count);
    if pdf_touch::button(ui, &label(lang, "ui-pdf-nav-prev"))
        .on_hover_text(label(lang, "ui-pdf-nav-prev-hint"))
        .clicked()
    {
        msg(out, PdfMsg::Previous);
    }
    let mut shown = view.page + 1;
    let drag = egui::DragValue::new(&mut shown)
        .range(1..=pages.max(1))
        .speed(0.2);
    let drag_resp = pdf_touch::add_wide(ui, drag);
    let page_a11y = label(lang, "ui-pdf-nav-page-a11y").into_owned();
    drag_resp.widget_info(move || {
        egui::WidgetInfo::labeled(egui::Role::SpinButton, true, page_a11y.clone())
    });
    if shown != view.page + 1 {
        msg(out, PdfMsg::GoTo(shown - 1));
    }
    let total = pages.to_string();
    ui.label(label_args(
        lang,
        "ui-pdf-nav-of-pages",
        &[("total", &total)],
    ));
    if pdf_touch::button(ui, &label(lang, "ui-pdf-nav-next"))
        .on_hover_text(label(lang, "ui-pdf-nav-next-hint"))
        .clicked()
    {
        msg(out, PdfMsg::Next);
    }
}

/// The zoom as the menu shows it: a fit, or a percentage.
pub(super) fn zoom_name(zoom: Zoom, lang: &LangState) -> String {
    match zoom {
        Zoom::FitWidth | Zoom::FitPage => label(lang, "ui-pdf-zoom-fit").into_owned(),
        Zoom::Percent(p) => {
            let pct = p.to_string();
            label_args(lang, "ui-pdf-zoom-percent", &[("percent", &pct)])
        }
    }
}

/// Draws the Fit width and Fit page zoom buttons.
pub(super) fn fit_presets(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let fit = view.zoom == Zoom::FitWidth;
    if ui
        .add(egui::Button::selectable(
            fit,
            label(lang, "ui-pdf-fit-width"),
        ))
        .on_hover_text(label(lang, "ui-pdf-fit-width-hint"))
        .clicked()
    {
        msg(out, PdfMsg::SetZoom(Zoom::FitWidth));
        ui.close();
    }
    let page = view.zoom == Zoom::FitPage;
    if ui
        .add(egui::Button::selectable(
            page,
            label(lang, "ui-pdf-fit-page"),
        ))
        .on_hover_text(label(lang, "ui-pdf-fit-page-hint"))
        .clicked()
    {
        msg(out, PdfMsg::SetZoom(Zoom::FitPage));
        ui.close();
    }
}
