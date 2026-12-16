//! The top bar of the help page: the back buttons, and the copy, edit and delete actions.

use eframe::egui;
use studyfrog_service::help::PageRef;

use super::{screen_name, send};
use crate::help_types::{HelpMsg, HelpState};
use crate::help_ui::current;
use crate::msg::Msg;
use crate::state::{Screen, State};

/// The row of buttons above the page: back, copy to my pages, or the actions of a page of your own.
pub(super) fn top_row(state: &State, help: &HelpState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        if !help.back.is_empty()
            && ui
                .button("Previous page")
                .on_hover_text("Goes to the page before this one.")
                .clicked()
        {
            send(out, HelpMsg::Back);
        }
        let from = help.came_from.filter(|s| *s != Screen::Help);
        if let Some(from) = from
            && ui
                .button(format!("Back to {}", screen_name(from)))
                .on_hover_text("Goes back to this.")
                .clicked()
        {
            send(out, HelpMsg::Leave);
        }
        if help.edit.is_some() || state.vault.is_none() {
            return;
        }
        match current(help) {
            PageRef::Supplied(_) => {
                if ui
                    .button("Copy to my pages")
                    .on_hover_text("Supplied pages are read-only; a copy is yours to change.")
                    .clicked()
                {
                    send(out, HelpMsg::Copy);
                }
            }
            PageRef::User(_) => user_actions(help, ui, out),
        }
    });
}

/// The edit and delete buttons of a page of your own; delete asks once more first.
fn user_actions(help: &HelpState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if ui
        .button("Edit")
        .on_hover_text("Opens this for editing.")
        .clicked()
    {
        send(out, HelpMsg::Edit);
    }
    if !help.ask_delete {
        if ui
            .button("Delete")
            .on_hover_text("Deletes this page of your own help after you confirm.")
            .clicked()
        {
            send(out, HelpMsg::AskDelete(true));
        }
        return;
    }
    ui.label("Delete this page for good?");
    if ui
        .button("Delete page")
        .on_hover_text("Deletes this page.")
        .clicked()
    {
        send(out, HelpMsg::Delete);
    }
    if ui
        .button("Keep it")
        .on_hover_text("Keeps it as it is.")
        .clicked()
    {
        send(out, HelpMsg::AskDelete(false));
    }
}
