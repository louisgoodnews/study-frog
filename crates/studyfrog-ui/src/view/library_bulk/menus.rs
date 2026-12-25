//! The bulk-edit menus of the library: set fields, tags and delete.
use eframe::egui::{self, Role, WidgetInfo};
use studyfrog_core::event::{Difficulty, difficulty_name};
use studyfrog_core::priority::{PRIORITIES, priority_name};
use studyfrog_core::status::{STATUSES, status_label};
use studyfrog_service::bulk::BulkEdit;

use super::{apply, send};
use crate::library_bulk::BulkMsg;
use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;

#[path = "tags_delete.rs"]
mod tags_delete;
pub(super) use self::tags_delete::{delete, tags};

/// Draws the menus that set the status, priority and difficulty of the selected items.
pub(super) fn menus(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.menu_button(label(lang, "library-bulk-set-status").as_ref(), |ui| {
        for s in STATUSES {
            if ui
                .button(status_label(s))
                .on_hover_text(label(lang, "library-bulk-set-status-item-hint").into_owned())
                .clicked()
            {
                apply(out, BulkEdit::Status(s));
                ui.close();
            }
        }
    })
    .response
    .on_hover_text(label(lang, "library-bulk-set-status-hint").into_owned());
    ui.menu_button(label(lang, "library-bulk-set-priority").as_ref(), |ui| {
        for p in PRIORITIES {
            if ui
                .button(priority_name(p))
                .on_hover_text(label(lang, "library-bulk-set-priority-item-hint").into_owned())
                .clicked()
            {
                apply(out, BulkEdit::Priority(p));
                ui.close();
            }
        }
    })
    .response
    .on_hover_text(label(lang, "library-bulk-set-priority-hint").into_owned());
    ui.menu_button(label(lang, "library-bulk-set-difficulty").as_ref(), |ui| {
        for d in [Difficulty::Easy, Difficulty::Medium, Difficulty::Difficult] {
            if ui
                .button(difficulty_name(d))
                .on_hover_text(label(lang, "library-bulk-set-difficulty-item-hint").into_owned())
                .clicked()
            {
                apply(out, BulkEdit::Difficulty(d));
                ui.close();
            }
        }
    })
    .response
    .on_hover_text(label(lang, "library-bulk-set-difficulty-hint").into_owned());
    let stacks_move = state.vault.iter().flat_map(|v| v.overview.stacks.iter());
    ui.menu_button(label(lang, "library-bulk-move-stack").as_ref(), |ui| {
        for s in stacks_move {
            let r = ui
                .button(&s.title)
                .on_hover_text(label(lang, "library-bulk-move-stack-item-hint").into_owned());
            r.widget_info(|| {
                let a11y = label_args(lang, "library-bulk-move-stack-a11y", &[("title", &s.title)]);
                WidgetInfo::labeled(Role::Button, true, a11y)
            });
            if r.clicked() {
                apply(out, BulkEdit::MoveTo(s.folder.clone()));
                ui.close();
            }
        }
    })
    .response
    .on_hover_text(label(lang, "library-bulk-move-stack-hint").into_owned());
    let stacks_add = state.vault.iter().flat_map(|v| v.overview.stacks.iter());
    ui.menu_button(label(lang, "library-bulk-add-stack").as_ref(), |ui| {
        for s in stacks_add {
            let r = ui
                .button(&s.title)
                .on_hover_text(label(lang, "library-bulk-add-stack-item-hint").into_owned());
            r.widget_info(|| {
                let a11y = label_args(lang, "library-bulk-add-stack-a11y", &[("title", &s.title)]);
                WidgetInfo::labeled(Role::Button, true, a11y)
            });
            if r.clicked() {
                apply(out, BulkEdit::AddTo(s.folder.clone()));
                ui.close();
            }
        }
    })
    .response
    .on_hover_text(label(lang, "library-bulk-add-stack-hint").into_owned());
}
