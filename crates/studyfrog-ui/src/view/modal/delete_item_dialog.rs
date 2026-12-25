use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// Draws the Delete item dialog for the named item, with its confirm and cancel buttons.
pub(in super::super) fn delete_item_dialog(
    title: &str,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal(|ui| {
        ui.strong(label(lang, "ui-modals-delete-title"));
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if icon_button(ui, Glyph::Close, &label(lang, "ui-modals-close"), false).clicked() {
                send(out, ModalMsg::Close);
            }
        });
    });
    ui.add_space(8.0);
    ui.label(label_args(
        lang,
        "ui-modals-delete-ask",
        &[("title", title)],
    ));
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        let del = egui::Button::new(
            RichText::new(label(lang, "ui-modals-delete")).color(ui.visuals().error_fg_color),
        );
        if ui
            .add(del)
            .on_hover_text(label(lang, "ui-modals-delete-hint"))
            .clicked()
        {
            send(out, ModalMsg::Close);
            out.push(Msg::Editor(MsgEditor::Edit(
                crate::msg::EditAction::ConfirmDelete,
            )));
        }
        if ui
            .button(label(lang, "common-cancel"))
            .on_hover_text(label(lang, "ui-modals-close-no-change-hint"))
            .clicked()
        {
            send(out, ModalMsg::Close);
        }
    });
}
