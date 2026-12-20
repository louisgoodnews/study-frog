//! The trash section of the settings screen (STORY-0327): the trashed items with the days left, and the
//! restore, delete-for-good and empty-trash actions.

use eframe::egui::{self, RichText};

use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::theme_space::rhythm_of;
use crate::trash_ui::{TrashMsg, TrashRow};
use crate::view::kit;

/// The section heading, looking like the other sections' headings but announced as a heading, so a
/// screen reader can jump to the list.
fn heading(ui: &mut egui::Ui, title: &str) {
    let r = rhythm_of(ui);
    ui.add_space((r.section - ui.spacing().item_spacing.y).max(0.0));
    let size = crate::typo::size(ui, crate::typo::Tier::Heading);
    let resp = ui.label(RichText::new(title).size(size).strong());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Heading, true, title));
}

/// Gives a button its accessible name (the item it acts on), so each row's buttons are told apart.
fn named(button: egui::Response, name: &str) -> egui::Response {
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    button
}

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
    heading(ui, &label(lang, "trash-title"));
    kit::measured(ui, |ui| {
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
            let restore = ui
                .button(label(lang, "trash-restore").into_owned())
                .on_hover_text(label(lang, "trash-restore-hint").into_owned());
            let name = label_args(lang, "trash-restore-named", &[("item", row.paths.as_str())]);
            if named(restore, &name).clicked() {
                send(out, TrashMsg::Restore(row.id.clone()));
            }
            let delete = ui
                .button(label(lang, "trash-delete-now").into_owned())
                .on_hover_text(label(lang, "trash-delete-now-hint").into_owned());
            let name = label_args(
                lang,
                "trash-delete-now-named",
                &[("item", row.paths.as_str())],
            );
            if named(delete, &name).clicked() {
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
        let hint = label(lang, "trash-empty-hint").into_owned();
        if ui.add(del).on_hover_text(hint).clicked() {
            send(out, TrashMsg::Empty);
        }
        let hint = label(lang, "trash-empty-cancel-hint").into_owned();
        if ui
            .button(label(lang, "common-cancel").into_owned())
            .on_hover_text(hint)
            .clicked()
        {
            send(out, TrashMsg::AskEmpty(false));
        }
    });
}
