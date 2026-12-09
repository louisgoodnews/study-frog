//! Vault messages: opening and closing the vault, navigation, the clock and the settings kept in it.

use super::bridge::in_place;
use crate::effect::{Effect, EffectVault};
use crate::msg::{Msg, MsgVault};
use crate::state::{Screen, State};
use crate::vault_ui::{open, open_typed_path, started, vault_opened};

/// Messages that start or open the vault, and the path being typed for it.
pub(super) fn open_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Vault(MsgVault::Started { app, error }) => in_place(state, |s| started(s, app, error)),
        Msg::Vault(MsgVault::PathEdited(text)) => {
            state.path_input = text;
            Vec::new()
        }
        Msg::Vault(MsgVault::BrowseVaultClicked) => {
            vec![Effect::Vault(EffectVault::PickVaultFolder)]
        }
        Msg::Vault(MsgVault::VaultFolderPicked(Some(path))) => in_place(state, |s| {
            open(
                State {
                    path_input: path.clone(),
                    ..s
                },
                path,
            )
        }),
        Msg::Vault(MsgVault::VaultFolderPicked(None)) => Vec::new(),
        Msg::Vault(MsgVault::OpenVaultClicked) => in_place(state, open_typed_path),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}

/// Messages about a vault that is open: recent vaults, its loading result, navigation and closing.
pub(super) fn recent_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Vault(MsgVault::OpenRecent(path)) => in_place(state, |s| {
            open(
                State {
                    path_input: path.clone(),
                    ..s
                },
                path,
            )
        }),
        Msg::Vault(MsgVault::VaultOpened(result)) => in_place(state, |s| vault_opened(s, result)),
        Msg::Vault(MsgVault::Navigate(screen)) => {
            in_place(state, |s| crate::nav::navigate(s, screen))
        }
        Msg::Vault(MsgVault::CloseVault) => {
            state.vault = None;
            state.screen = Screen::Welcome;
            state.polling = false;
            Vec::new()
        }
        Msg::Vault(MsgVault::DismissNotice) => {
            state.notice = None;
            Vec::new()
        }
        _ => unreachable!("the router sends only this group's messages here"),
    }
}

/// The clock message: every clock in the app ticks once.
pub(super) fn tick_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Vault(MsgVault::Tick) => tick(state),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}

/// One tick of every clock in the app. Their effects are gathered in the order they were produced.
fn tick(state: &mut State) -> Vec<Effect> {
    crate::setup::memory::tick(state);
    let polled = crate::poll_ui::tick(state);
    let more = crate::reminder_ui::tick(state);
    crate::view_time::tick(state);
    let ended = crate::run_clock::tick_in_place(state);
    crate::editor_leave::expire(state);
    let saved = crate::editor_save::tick_in_place(state);
    let focus = crate::focus_ui::tick(state);
    let timed = crate::setup::mock_exam::clock::tick_in_place(state);
    [polled, more, ended, saved, focus, timed].concat()
}

/// Results of background work and the vault's settings: reminders, polls, saved settings, reading options.
pub(super) fn settings_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Vault(MsgVault::RemindersDue(r)) => {
            in_place(state, |s| crate::reminder_ui::arrived(s, r))
        }
        Msg::Vault(MsgVault::VaultPolled(result)) => {
            in_place(state, |s| crate::poll_ui::vault_polled(s, result))
        }
        Msg::Vault(MsgVault::AppSettingsSaved(result)) => {
            in_place(state, |s| crate::app_settings_ui::saved(s, result))
        }
        Msg::Vault(MsgVault::SetAnswerEngine(engine)) => {
            in_place(state, |s| crate::reading_test::set_answer_engine(s, engine))
        }
        Msg::Vault(MsgVault::SetChoiceGrading(scheme)) => in_place(state, |s| {
            crate::reading_test::set_choice_grading(s, scheme)
        }),
        Msg::Vault(MsgVault::SetSpeechModel(model)) => {
            in_place(state, |s| crate::speech_choice::set(s, model))
        }
        Msg::Vault(MsgVault::SetTrackViews(on)) => {
            in_place(state, |s| crate::app_settings_ui::set_track_views(s, on))
        }
        _ => unreachable!("the router sends only this group's messages here"),
    }
}

/// Activity, the first-visit mark and the card type chosen on create (which the import screen uses).
pub(super) fn flags_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Vault(MsgVault::Activity) => in_place(state, crate::view_time::activity),
        Msg::Vault(MsgVault::TouchSeen) => in_place(state, crate::app_settings_ui::touch_seen),
        Msg::Vault(m @ MsgVault::CardTypeChosen(_)) => {
            in_place(state, |s| crate::import_ui::update(s, Msg::Vault(m)))
        }
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
