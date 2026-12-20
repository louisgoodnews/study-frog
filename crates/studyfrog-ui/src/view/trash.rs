//! The trash section of the settings screen (STORY-0327): the trashed items with the days left, and the
//! restore, delete-for-good and empty-trash actions.

use eframe::egui::{self, RichText};

use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::trash_ui::{TrashMsg, TrashRow};
use crate::view::kit;

/// Pushes a trash message onto the output.
fn send(out: &mut Vec<Msg>, m: TrashMsg) {
    out.push(Msg::Trash(m));
}

/// The section. It asks for the trash when the rows are not read yet, and shows nothing without a vault.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if state.vault.is_none() {
        return;
    }
    let lang = &state.lang;
    let weak = palette_of(ui).text_weak;
    kit::section(ui, &label(lang, "trash-title"));
    kit::reading(ui, |ui| {
        ui.label(RichText::new(label(lang, "trash-hint").into_owned()).color(weak));
    });
    match &state.trash.rows {
        None => {
            send(out, TrashMsg::Refresh);
            ui.spinner();
        }
        Some(rows) if rows.is_empty() => {
            ui.label(label(lang, "trash-empty-state").into_owned());
        }
        Some(rows) => {
            for row in rows {
                row_card(state, row, ui, out);
            }
            empty_actions(state, ui, out);
        }
    }
}

/// Draws one trashed deletion: its paths, its date, the days left, and its restore and delete actions.
fn row_card(state: &State, row: &TrashRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let days = row.days_left.to_string();
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(row.paths.as_str()).strong());
        ui.label(label_args(
            lang,
            "trash-deleted-on",
            &[("date", row.deleted.as_str())],
        ));
        ui.label(label_args(
            lang,
            "trash-days-left",
            &[("days", days.as_str())],
        ));
        ui.horizontal(|ui| {
            if ui
                .button(label(lang, "trash-restore").into_owned())
                .on_hover_text(label(lang, "trash-restore-hint").into_owned())
                .clicked()
            {
                send(out, TrashMsg::Restore(row.id.clone()));
            }
            if ui
                .button(label(lang, "trash-delete-now").into_owned())
                .on_hover_text(label(lang, "trash-delete-now-hint").into_owned())
                .clicked()
            {
                send(out, TrashMsg::DeleteForever(row.id.clone()));
            }
        });
    });
}

/// The empty-trash button, and its confirmation once it is pressed.
fn empty_actions(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    if !state.trash.asking_empty {
        let button = ui
            .button(label(lang, "trash-empty").into_owned())
            .on_hover_text(label(lang, "trash-empty-hint").into_owned());
        if button.clicked() {
            send(out, TrashMsg::AskEmpty(true));
        }
        return;
    }
    ui.label(label(lang, "trash-empty-ask").into_owned());
    ui.horizontal(|ui| {
        let confirm = label(lang, "trash-empty-confirm").into_owned();
        let del = egui::Button::new(RichText::new(confirm).color(ui.visuals().error_fg_color));
        if ui.add(del).clicked() {
            send(out, TrashMsg::Empty);
        }
        if ui
            .button(label(lang, "common-cancel").into_owned())
            .clicked()
        {
            send(out, TrashMsg::AskEmpty(false));
        }
    });
}
