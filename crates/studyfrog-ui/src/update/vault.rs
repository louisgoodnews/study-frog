//! Messages of the vault: opening and closing it, navigation, the clock and the settings kept in it.

use crate::effect::{Effect, EffectVault};
use crate::msg::{Msg, MsgVault};
use crate::state::{Screen, State};
use crate::vault_ui::{open, open_typed_path, started, vault_opened};

/// Applies one vault message.
pub(super) fn vault(state: State, msg: MsgVault) -> (State, Vec<Effect>) {
    match msg {
        MsgVault::Started { app, error } => started(state, app, error),
        MsgVault::PathEdited(text) => {
            let mut state = state;
            state.path_input = text;
            (state, Vec::new())
        }
        MsgVault::BrowseVaultClicked => (state, vec![Effect::Vault(EffectVault::PickVaultFolder)]),
        MsgVault::VaultFolderPicked(Some(path)) => open(
            State {
                path_input: path.clone(),
                ..state
            },
            path,
        ),
        MsgVault::VaultFolderPicked(None) => (state, Vec::new()),
        MsgVault::OpenVaultClicked => open_typed_path(state),
        MsgVault::OpenRecent(path) => open(
            State {
                path_input: path.clone(),
                ..state
            },
            path,
        ),
        MsgVault::VaultOpened(result) => vault_opened(state, result),
        MsgVault::Navigate(screen) => crate::nav::navigate(state, screen),
        MsgVault::CloseVault => (
            State {
                vault: None,
                screen: Screen::Welcome,
                polling: false,
                ..state
            },
            Vec::new(),
        ),
        MsgVault::DismissNotice => (
            State {
                notice: None,
                ..state
            },
            Vec::new(),
        ),
        MsgVault::Tick => tick(state),
        MsgVault::RemindersDue(r) => crate::reminder_ui::arrived(state, r),
        MsgVault::VaultPolled(result) => crate::poll_ui::vault_polled(state, result),
        MsgVault::AppSettingsSaved(result) => crate::app_settings_ui::saved(state, result),
        MsgVault::SetAnswerEngine(engine) => crate::reading_test::set_answer_engine(state, engine),
        MsgVault::SetChoiceGrading(scheme) => {
            crate::reading_test::set_choice_grading(state, scheme)
        }
        MsgVault::SetTrackViews(on) => crate::app_settings_ui::set_track_views(state, on),
        MsgVault::TouchSeen => crate::app_settings_ui::touch_seen(state),
        MsgVault::Activity => crate::view_time::activity(state),
        m @ MsgVault::CardTypeChosen(_) => crate::import_ui::update(state, Msg::Vault(m)),
    }
}

/// One tick of every clock in the app. Their effects are gathered in the order they were produced.
fn tick(state: State) -> (State, Vec<Effect>) {
    let (state, _) = crate::setup::memory::tick(state);
    let (state, polled) = crate::poll_ui::tick(state);
    let (state, more) = crate::reminder_ui::tick(state);
    let (state, _) = crate::view_time::tick(state);
    let (state, ended) = crate::run_clock::tick(state);
    let (state, saved) = crate::editor_save::tick(crate::editor_leave::expire(state));
    let (state, focus) = crate::focus_ui::tick(state);
    let (state, timed) = crate::setup::mock_exam::clock::tick(state);
    (state, [polled, more, ended, saved, focus, timed].concat())
}
