//! Vault messages: opening and closing the vault, navigation, the clock and the settings kept in it.

use crate::effect::{Effect, EffectVault};
use crate::msg::{Msg, MsgVault};
use crate::state::{Screen, State};
use crate::vault_ui::{open, open_typed_path, started, vault_opened};

/// Messages that start or open the vault, and the path being typed for it.
pub(super) fn open_group(state: State, msg: Msg) -> (State, Vec<Effect>) {
    match msg {
        Msg::Vault(MsgVault::Started { app, error }) => started(state, app, error),
        Msg::Vault(MsgVault::PathEdited(text)) => {
            let mut state = state;
            state.path_input = text;
            (state, Vec::new())
        }
        Msg::Vault(MsgVault::BrowseVaultClicked) => {
            (state, vec![Effect::Vault(EffectVault::PickVaultFolder)])
        }
        Msg::Vault(MsgVault::VaultFolderPicked(Some(path))) => open(
            State {
                path_input: path.clone(),
                ..state
            },
            path,
        ),
        Msg::Vault(MsgVault::VaultFolderPicked(None)) => (state, Vec::new()),
        Msg::Vault(MsgVault::OpenVaultClicked) => open_typed_path(state),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}

/// Messages about a vault that is open: recent vaults, its loading result, navigation and closing.
pub(super) fn recent_group(state: State, msg: Msg) -> (State, Vec<Effect>) {
    match msg {
        Msg::Vault(MsgVault::OpenRecent(path)) => open(
            State {
                path_input: path.clone(),
                ..state
            },
            path,
        ),
        Msg::Vault(MsgVault::VaultOpened(result)) => vault_opened(state, result),
        Msg::Vault(MsgVault::Navigate(screen)) => crate::nav::navigate(state, screen),
        Msg::Vault(MsgVault::CloseVault) => (
            State {
                vault: None,
                screen: Screen::Welcome,
                polling: false,
                ..state
            },
            Vec::new(),
        ),
        Msg::Vault(MsgVault::DismissNotice) => (
            State {
                notice: None,
                ..state
            },
            Vec::new(),
        ),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}

/// The clock message: every clock in the app ticks once.
pub(super) fn tick_group(state: State, msg: Msg) -> (State, Vec<Effect>) {
    match msg {
        Msg::Vault(MsgVault::Tick) => {
            let mut state = state;
            let effects = tick(&mut state);
            (state, effects)
        }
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
pub(super) fn settings_group(state: State, msg: Msg) -> (State, Vec<Effect>) {
    match msg {
        Msg::Vault(MsgVault::RemindersDue(r)) => crate::reminder_ui::arrived(state, r),
        Msg::Vault(MsgVault::VaultPolled(result)) => crate::poll_ui::vault_polled(state, result),
        Msg::Vault(MsgVault::AppSettingsSaved(result)) => {
            crate::app_settings_ui::saved(state, result)
        }
        Msg::Vault(MsgVault::SetAnswerEngine(engine)) => {
            crate::reading_test::set_answer_engine(state, engine)
        }
        Msg::Vault(MsgVault::SetChoiceGrading(scheme)) => {
            crate::reading_test::set_choice_grading(state, scheme)
        }
        Msg::Vault(MsgVault::SetSpeechModel(model)) => crate::speech_choice::set(state, model),
        Msg::Vault(MsgVault::SetTrackViews(on)) => {
            crate::app_settings_ui::set_track_views(state, on)
        }
        _ => unreachable!("the router sends only this group's messages here"),
    }
}

/// Activity, the first-visit mark and the card type chosen on create (which the import screen uses).
pub(super) fn flags_group(state: State, msg: Msg) -> (State, Vec<Effect>) {
    match msg {
        Msg::Vault(MsgVault::Activity) => crate::view_time::activity(state),
        Msg::Vault(MsgVault::TouchSeen) => crate::app_settings_ui::touch_seen(state),
        Msg::Vault(m @ MsgVault::CardTypeChosen(_)) => {
            crate::import_ui::update(state, Msg::Vault(m))
        }
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
