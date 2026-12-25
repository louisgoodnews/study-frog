use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// Draws the bottom row of the PDF export dialog: Cancel, and the Export PDF button, which is enabled once a destination is set and runs on Enter.
pub(in super::super) fn bottom_actions(
    form: &PdfExportState,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal(|ui| {
        let cancel = ui
            .button(label(lang, "ui-pdf-cancel"))
            .on_hover_text(label(lang, "ui-pdf-close-no-change-hint"));
        let cancel_a11y = label(lang, "ui-pdf-export-cancel-a11y").into_owned();
        cancel.widget_info(move || WidgetInfo::labeled(Role::Button, true, cancel_a11y.clone()));
        if cancel.clicked() {
            out.push(Msg::Modal(ModalMsg::Close));
        }

        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            let can_export = !form.busy && !form.destination.trim().is_empty();
            let submit_label = if form.busy {
                label(lang, "ui-pdf-export-busy")
            } else {
                label(lang, "ui-pdf-export-submit")
            };
            let submit = ui
                .add_enabled(can_export, egui::Button::new(submit_label))
                .on_hover_text(label(lang, "ui-pdf-export-submit-hint"));
            let submit_a11y = label(lang, "ui-pdf-export-submit").into_owned();
            submit
                .widget_info(move || WidgetInfo::labeled(Role::Button, true, submit_a11y.clone()));
            if (submit.clicked() || (ui.input(|i| i.key_pressed(Key::Enter)) && can_export))
                && !form.busy
            {
                send(out, PdfExportMsg::Submit);
            }
        });
    });
}

/// Draw the PDF export dialog.
pub fn draw(state: &State, form: &PdfExportState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    let lang = &state.lang;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label(lang, "ui-pdf-export-title"))
                .strong()
                .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
        );
        let target = target_label(state, &form.target, lang);
        ui.label(
            RichText::new(label_args(
                lang,
                "ui-pdf-export-target-wrap",
                &[("target", &target)],
            ))
            .color(p.text_weak),
        );
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            let close = label(lang, "ui-pdf-close");
            if icon_button(ui, Glyph::Close, &close, false).clicked() {
                out.push(Msg::Modal(ModalMsg::Close));
            }
        });
    });

    ui.add_space(12.0);
    options_row(form, lang, ui, out);
    ui.add_space(8.0);
    checkboxes_row(form, lang, ui, out);
    ui.add_space(8.0);
    destination_row(form, lang, ui, out);

    if let Some(status) = &form.status {
        ui.add_space(4.0);
        ui.label(RichText::new(status).color(p.accent));
    }

    ui.add_space(12.0);
    super::super::modal_pdf_preview::draw_preview_with_lang(form, lang, ui);

    ui.add_space(16.0);
    bottom_actions(form, lang, ui, out);
}
