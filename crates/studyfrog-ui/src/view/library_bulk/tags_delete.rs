//! Tagging and delete confirmation controls for bulk library edits.

use eframe::egui;
use studyfrog_service::bulk::BulkEdit;

use super::{BulkMsg, apply, send};
use crate::model::ui_language::{label, label_count_args};
use crate::msg::Msg;
use crate::state::State;
use crate::view::widgets::text_field;

/// Draws the tag field with buttons that add or remove the tag from the selected items.
pub(in super::super) fn tags(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let tag = state.library.tag_input.trim().to_owned();
    let tag_label = label(lang, "library-bulk-tag");
    if let Some(text) = text_field(ui, tag_label.as_ref(), &state.library.tag_input, "", 1) {
        send(out, BulkMsg::TagInput(text));
    }
    let on = !tag.is_empty();
    if ui
        .add_enabled(
            on,
            egui::Button::new(label(lang, "library-bulk-add-tag").as_ref()),
        )
        .on_hover_text(label(lang, "library-bulk-add-tag-hint").into_owned())
        .clicked()
    {
        apply(out, BulkEdit::AddTag(tag.clone()));
    }
    if ui
        .add_enabled(
            on,
            egui::Button::new(label(lang, "library-bulk-remove-tag").as_ref()),
        )
        .on_hover_text(label(lang, "library-bulk-remove-tag-hint").into_owned())
        .clicked()
    {
        apply(out, BulkEdit::RemoveTag(tag));
    }
}

/// Draws the delete button, and after a confirmation the question and the buttons to delete or keep the selected items.
pub(in super::super) fn delete(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let n = state.library.selected.len();
    if !state.library.confirm_delete {
        if ui
            .button(label(lang, "folders-dialog-delete").as_ref())
            .on_hover_text(label(lang, "library-bulk-delete-hint").into_owned())
            .clicked()
        {
            apply(out, BulkEdit::Delete);
        }
        return;
    }
    ui.label(label_count_args(
        lang,
        "library-bulk-delete-ask",
        "n",
        n,
        &[],
    ));
    if ui
        .button(label(lang, "library-bulk-delete-yes").as_ref())
        .on_hover_text(label(lang, "library-bulk-delete-yes-hint").into_owned())
        .clicked()
    {
        apply(out, BulkEdit::Delete);
    }
    if ui
        .button(label(lang, "library-bulk-delete-keep").as_ref())
        .on_hover_text(label(lang, "library-bulk-delete-keep-hint").into_owned())
        .clicked()
    {
        send(out, BulkMsg::AskDelete(false));
    }
}
