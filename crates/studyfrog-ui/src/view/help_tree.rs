//! The page tree of the help screen (EPIC-073, STORY-0227): the FrogScript reference, the groups of supplied pages and
//! the user's own pages, each group on a redesign card. The same entries and actions as before.
use eframe::egui;
use studyfrog_service::help::{PAGES, PageRef, SECTIONS, title_of, user_title};

use crate::console_ui::ConsoleMsg;
use crate::help_types::HelpMsg;
use crate::help_ui::current;
use crate::model::ui_language::LangState;
use crate::msg::{Msg, MsgVault};
use crate::script_studio::wiki_panel::WikiMsg;
use crate::state::{Screen, State};
use crate::theme_space::rhythm_of;
use crate::view::help::tr_lang;
use crate::view::{home_hero, kit};

/// Pushes a help message onto the output.
fn send(out: &mut Vec<Msg>, m: HelpMsg) {
    out.push(Msg::Help(m));
}

/// Draws a selectable button for a help page, highlighted when it is open, and sends the open message when clicked.
fn entry(
    lang: &LangState,
    ui: &mut egui::Ui,
    open: bool,
    title: &str,
    page: PageRef,
    out: &mut Vec<Msg>,
) {
    let width = ui.available_width();
    let button = egui::Button::selectable(open, title).min_size(egui::vec2(width, 24.0));
    if ui
        .add(button)
        .on_hover_text(tr_lang(lang, "ui-misc-help-open-hint"))
        .clicked()
    {
        send(out, HelpMsg::Open(page));
    }
}

/// Insets scroll contents from the floating scrollbar by the card padding (TASK-0332, DEC-0069).
pub(super) fn inset(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let pad = rhythm_of(ui).card.round() as i8;
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(pad, 0))
        .show(ui, add);
}

/// The whole tree: one card for the FrogScript reference, one per group of pages, one for the user's pages.
pub(super) fn tree(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let shown = current(&state.help);
    home_hero::card_spanning(ui, |ui| frogscript(state, ui, out));
    ui.add_space(6.0);
    for (section, name) in SECTIONS {
        home_hero::card_spanning(ui, |ui| {
            kit::caption(ui, name);
            for p in PAGES.iter().filter(|p| p.section == section) {
                let page = PageRef::Supplied(p.id.to_owned());
                entry(
                    &state.lang,
                    ui,
                    shown == page,
                    title_of(p.text, p.id),
                    page,
                    out,
                );
            }
        });
        ui.add_space(6.0);
    }
    home_hero::card_spanning(ui, |ui| user_pages(state, &shown, ui, out));
    ui.add_space(6.0);
    crate::view::tutorial::tutorials(state, ui, out);
}

/// Draws the FrogScript section of the help tree: a link to its reference, or a note that a vault must be open first.
fn frogscript(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    kit::caption(ui, &tr_lang(lang, "ui-misc-help-frogscript"));
    if state.vault.is_none() {
        ui.weak(tr_lang(lang, "ui-misc-help-frogscript-need-vault"));
    } else if ui
        .button(tr_lang(lang, "ui-misc-help-frogscript-ref"))
        .on_hover_text(tr_lang(lang, "ui-misc-help-frogscript-ref-hint"))
        .clicked()
    {
        out.push(Msg::Console(ConsoleMsg::Wiki(WikiMsg::Show)));
        out.push(Msg::Vault(MsgVault::Navigate(Screen::Console)));
    }
}

/// Draws the list of the vault user pages with buttons to add a page and to ask the assistant about them.
fn user_pages(state: &State, shown: &PageRef, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    kit::caption(ui, &tr_lang(lang, "ui-misc-help-user-pages"));
    for u in &state.help.user {
        let page = PageRef::User(u.file.clone());
        entry(lang, ui, *shown == page, user_title(u), page, out);
    }
    if state.vault.is_none() {
        ui.weak(tr_lang(lang, "ui-misc-help-user-need-vault"));
        return;
    }
    if ui
        .button(tr_lang(lang, "ui-misc-help-new-page"))
        .on_hover_text(tr_lang(lang, "ui-misc-help-new-page-hint"))
        .clicked()
    {
        send(out, HelpMsg::New);
    }
    if ui
        .button(tr_lang(lang, "ui-misc-help-ask-assistant"))
        .on_hover_text(tr_lang(lang, "ui-misc-help-ask-assistant-hint"))
        .clicked()
    {
        let on = crate::agent_types::AgentMsg::UseHelpPages(true);
        out.push(Msg::Agent(on));
        out.push(Msg::Vault(MsgVault::Navigate(Screen::Agent)));
    }
}
