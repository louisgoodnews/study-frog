//! The top bar of the help page: the back buttons, and the copy, edit and delete actions.

use eframe::egui;
use studyfrog_service::help::PageRef;

use super::{send, tr_lang, tr_lang_args};
use crate::help_types::{HelpMsg, HelpState};
use crate::help_ui::current;
use crate::model::ui_language::LangState;
use crate::msg::Msg;
use crate::state::{Screen, State};

/// The localized name of a screen for "Back to ...".
fn localized_screen_name(lang: &LangState, screen: Screen) -> String {
    match screen {
        Screen::Welcome => tr_lang(lang, "ui-misc-help-screen-welcome").into_owned(),
        Screen::Editor => tr_lang(lang, "ui-misc-help-screen-editor").into_owned(),
        Screen::Pdf => tr_lang(lang, "ui-misc-help-screen-pdf").into_owned(),
        other => crate::history::localized_screen_title(lang, other).into_owned(),
    }
}

/// The row of buttons above the page: back, copy to my pages, or the actions of a page of your own.
pub(super) fn top_row(state: &State, help: &HelpState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.horizontal_wrapped(|ui| {
        if !help.back.is_empty()
            && ui
                .button(tr_lang(lang, "ui-misc-help-prev-page"))
                .on_hover_text(tr_lang(lang, "ui-misc-help-prev-page-hint"))
                .clicked()
        {
            send(out, HelpMsg::Back);
        }
        let from = help.came_from.filter(|s| *s != Screen::Help);
        if let Some(from) = from {
            let screen = localized_screen_name(lang, from);
            if ui
                .button(tr_lang_args(
                    lang,
                    "ui-misc-help-back-to",
                    &[("screen", &screen)],
                ))
                .on_hover_text(tr_lang(lang, "ui-misc-help-back-to-hint"))
                .clicked()
            {
                send(out, HelpMsg::Leave);
            }
        }
        if help.edit.is_some() || state.vault.is_none() {
            return;
        }
        match current(help) {
            PageRef::Supplied(_) => {
                if ui
                    .button(tr_lang(lang, "ui-misc-help-copy"))
                    .on_hover_text(tr_lang(lang, "ui-misc-help-copy-hint"))
                    .clicked()
                {
                    send(out, HelpMsg::Copy);
                }
            }
            PageRef::User(_) => user_actions(lang, help, ui, out),
        }
    });
}

/// The edit and delete buttons of a page of your own; delete asks once more first.
fn user_actions(lang: &LangState, help: &HelpState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if ui
        .button(tr_lang(lang, "ui-misc-edit"))
        .on_hover_text(tr_lang(lang, "ui-misc-edit-hint"))
        .clicked()
    {
        send(out, HelpMsg::Edit);
    }
    if !help.ask_delete {
        if ui
            .button(tr_lang(lang, "ui-misc-help-delete"))
            .on_hover_text(tr_lang(lang, "ui-misc-help-delete-hint"))
            .clicked()
        {
            send(out, HelpMsg::AskDelete(true));
        }
        return;
    }
    ui.label(tr_lang(lang, "ui-misc-help-delete-confirm"));
    if ui
        .button(tr_lang(lang, "ui-misc-help-delete-yes"))
        .on_hover_text(tr_lang(lang, "ui-misc-help-delete-yes-hint"))
        .clicked()
    {
        send(out, HelpMsg::Delete);
    }
    if ui
        .button(tr_lang(lang, "ui-misc-help-delete-keep"))
        .on_hover_text(tr_lang(lang, "ui-misc-help-delete-keep-hint"))
        .clicked()
    {
        send(out, HelpMsg::AskDelete(false));
    }
}
