//! The right-hand buttons of the top bar: profile and vault, settings, help, Zen mode and notifications.
use eframe::egui;

use eframe::egui::Rect;

use crate::chrome::{Menu, unread};
use crate::help_types::HelpMsg;
use crate::model::ui_language::label;
use crate::msg::{Msg, MsgVault};
use crate::state::{Screen, State};
use crate::view::icons::{Glyph, icon_button};
use crate::view::navbar::toggle;

/// The help button of the top bar, which opens the help of the screen on show.
pub(super) fn help_button(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let help = icon_button(
        ui,
        Glyph::Help,
        &label(&state.lang, "shell-help-hint"),
        state.screen == Screen::Help,
    );
    if help.clicked() {
        out.push(Msg::Help(HelpMsg::ForScreen));
    }
}

/// Right to left: profile, settings, help, notifications.
pub(super) fn right_cluster(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
    anchors: &mut Vec<(Menu, Rect)>,
) {
    let lang = &state.lang;
    let profile = icon_button(
        ui,
        Glyph::Person,
        &label(lang, "shell-profile-hint"),
        state.chrome.menu == Some(Menu::Profile),
    );
    if profile.clicked() {
        toggle(out, Menu::Profile);
    }
    anchors.push((Menu::Profile, profile.rect));
    if icon_button(
        ui,
        Glyph::Gear,
        &label(lang, "shell-settings-hint"),
        state.screen == Screen::Settings,
    )
    .clicked()
    {
        out.push(Msg::Vault(MsgVault::Navigate(Screen::Settings)));
    }
    help_button(state, ui, out);
    crate::view::zen::button(state, ui, out);
    let bell = icon_button(
        ui,
        Glyph::Bell,
        &label(lang, "shell-notifications-hint"),
        state.chrome.menu == Some(Menu::Notifications),
    );
    if bell.clicked() {
        toggle(out, Menu::Notifications);
    }
    let n = unread(&state.chrome);
    if n > 0 {
        super::unread_badge(ui, bell.rect, n);
    }
    anchors.push((Menu::Notifications, bell.rect));
    crate::view::focus_bar::pill(state, ui, out);
}
