//! The action row above the pages: turn, move, delete with its confirmation, undo, start over, and add a file.

use eframe::egui;

use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::pdf_arrange_types::{Arrange, ArrangeMsg};

use super::send;

/// The row of page actions: turn and move the chosen page, delete it with a confirmation, undo,
/// start over, and add another PDF.
pub(super) fn actions(a: &Arrange, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        let some = a.selected.is_some();
        for (key, msg) in [
            ("ui-pdf-arrange-turn-left", ArrangeMsg::Rotate(-90)),
            ("ui-pdf-arrange-turn-right", ArrangeMsg::Rotate(90)),
            ("ui-pdf-arrange-move-earlier", ArrangeMsg::Move(-1)),
            ("ui-pdf-arrange-move-later", ArrangeMsg::Move(1)),
        ] {
            if ui
                .add_enabled(some && !a.busy, egui::Button::new(label(lang, key)))
                .on_hover_text(label(lang, "ui-pdf-arrange-action-hint"))
                .clicked()
            {
                send(out, msg);
            }
        }
        if a.confirm_delete {
            ui.label(egui::RichText::new(label(lang, "ui-pdf-arrange-delete-ask")).strong());
            if ui
                .add_enabled(
                    !a.busy,
                    egui::Button::new(label(lang, "ui-pdf-arrange-delete-confirm")),
                )
                .on_hover_text(label(lang, "ui-pdf-arrange-delete-confirm-hint"))
                .clicked()
            {
                send(out, ArrangeMsg::Delete);
            }
            if ui
                .button(label(lang, "ui-pdf-arrange-keep"))
                .on_hover_text(label(lang, "ui-pdf-arrange-keep-hint"))
                .clicked()
            {
                send(out, ArrangeMsg::KeepPage);
            }
        } else if ui
            .add_enabled(
                some && !a.busy,
                egui::Button::new(label(lang, "ui-pdf-arrange-delete")),
            )
            .on_hover_text(label(lang, "ui-pdf-arrange-delete-hint"))
            .clicked()
        {
            send(out, ArrangeMsg::AskDelete);
        }
        ui.separator();
        if ui
            .add_enabled(
                !a.undo.is_empty(),
                egui::Button::new(label(lang, "ui-pdf-arrange-undo")),
            )
            .on_hover_text(label(lang, "ui-pdf-arrange-undo-hint"))
            .clicked()
        {
            send(out, ArrangeMsg::Undo);
        }
        if ui
            .button(label(lang, "ui-pdf-arrange-reset"))
            .on_hover_text(label(lang, "ui-pdf-arrange-reset-hint"))
            .clicked()
        {
            send(out, ArrangeMsg::Reset);
        }
        if ui
            .button(label(lang, "ui-pdf-arrange-add"))
            .on_hover_text(label(lang, "ui-pdf-arrange-add-hint"))
            .clicked()
        {
            send(out, ArrangeMsg::AddFile);
        }
    });
}
