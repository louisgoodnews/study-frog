use super::super::*;
use super::send;
use crate::model::ui_language::{LangState, label};

/// Draws the checkboxes for the title page, the table of contents and the page numbers.
pub fn checkboxes_row(
    form: &PdfExportState,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal_wrapped(|ui| {
        let mut tp = form.options.title_page;
        let tp_label = label(lang, "ui-pdf-export-title-page");
        let tp_a11y = label(lang, "ui-pdf-export-title-page-a11y").into_owned();
        let r1 = ui.checkbox(&mut tp, tp_label);
        r1.widget_info(move || WidgetInfo::labeled(Role::CheckBox, true, tp_a11y.clone()));
        if r1.changed() {
            send(out, PdfExportMsg::SetTitlePage(tp));
        }

        let mut toc = form.options.table_of_contents;
        let toc_label = label(lang, "ui-pdf-export-toc");
        let toc_a11y = label(lang, "ui-pdf-export-toc-a11y").into_owned();
        let r2 = ui.checkbox(&mut toc, toc_label);
        r2.widget_info(move || WidgetInfo::labeled(Role::CheckBox, true, toc_a11y.clone()));
        if r2.changed() {
            send(out, PdfExportMsg::SetToc(toc));
        }

        let mut num = form.options.page_numbers;
        let num_label = label(lang, "ui-pdf-export-page-numbers");
        let num_a11y = label(lang, "ui-pdf-export-page-numbers-a11y").into_owned();
        let r3 = ui.checkbox(&mut num, num_label);
        r3.widget_info(move || WidgetInfo::labeled(Role::CheckBox, true, num_a11y.clone()));
        if r3.changed() {
            send(out, PdfExportMsg::SetPageNumbers(num));
        }

        let mut ans = form.options.show_answers;
        let ans_label = label(lang, "ui-pdf-export-show-answers");
        let ans_a11y = label(lang, "ui-pdf-export-show-answers-a11y").into_owned();
        let r4 = ui.checkbox(&mut ans, ans_label);
        r4.widget_info(move || WidgetInfo::labeled(Role::CheckBox, true, ans_a11y.clone()));
        if r4.changed() {
            send(out, PdfExportMsg::SetShowAnswers(ans));
        }
    });
}

/// Draws the destination field for the PDF with its Browse button, sending edits and the browse request.
pub fn destination_row(
    form: &PdfExportState,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal(|ui| {
        let text = form.destination.clone();
        let dest_label = label(lang, "ui-pdf-export-dest-label");
        if let Some(t) = text_field(ui, &dest_label, &text, "", 1) {
            send(out, PdfExportMsg::EditDestination(t));
        }
        let b = ui
            .button(label(lang, "ui-pdf-export-browse"))
            .on_hover_text(label(lang, "ui-pdf-export-browse-hint"));
        let browse_a11y = label(lang, "ui-pdf-export-browse-a11y").into_owned();
        b.widget_info(move || WidgetInfo::labeled(Role::Button, true, browse_a11y.clone()));
        if b.clicked() {
            send(out, PdfExportMsg::BrowseDestination);
        }
    });
}
