//! User profiles: each has its own settings (recent vaults, reading speed) and keys. Switching closes
//! the vault and opens the profile's own last vault. Pure.
use crate::effect::EffectBackup;

use studyfrog_config::profiles::{Profiles, name_problem};
use studyfrog_core::settings::AppSettings;

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::state::{Notice, NoticeKind, Screen, State};

/// The profile menu's state.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProfileState {
    /// The profiles and the one in use.
    pub list: Profiles,
    /// The name typed for a new profile.
    pub draft: String,
    /// The profile asked to be deleted, waiting for a second click.
    pub confirm_delete: Option<String>,
}

/// Messages about profiles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileMsg {
    /// The profiles were read at start-up.
    Loaded(Profiles),
    /// The new profile's name changed.
    Draft(String),
    /// Create the typed profile and switch to it.
    Create,
    /// Switch to a profile.
    Switch(String),
    /// Ask to delete a profile (needs a second click).
    AskDelete(String),
    /// Delete the profile that was asked about.
    ConfirmDelete,
    /// Forget the question.
    CancelDelete,
    /// A profile change finished: the profiles and the settings now in use.
    Changed(Result<Box<(Profiles, AppSettings)>, String>),
}

/// Shows an error notice with the text and returns no effects.
fn failed(state: &mut State, text: String) -> Vec<Effect> {
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text,
    });
    Vec::new()
}

/// Handle the profile messages. A finished switch opens the profile's vault; the rest are applied in place by
/// [`apply`].
pub fn update(state: &mut State, msg: ProfileMsg) -> Vec<Effect> {
    match msg {
        ProfileMsg::Changed(Ok(both)) => {
            let (list, app) = *both;
            changed(state, list, app)
        }
        m => apply(state, m),
    }
}

/// Applies one profile message to the state in place and returns its effects.
pub fn apply(state: &mut State, msg: ProfileMsg) -> Vec<Effect> {
    match msg {
        ProfileMsg::Loaded(list) => state.profiles.list = list,
        ProfileMsg::Draft(draft) => state.profiles.draft = draft,
        ProfileMsg::Create => {
            let name = state.profiles.draft.trim().to_owned();
            return match name_problem(&name, &state.profiles.list.names) {
                Some(why) => failed(state, why),
                None => vec![Effect::Backup(EffectBackup::CreateProfile(name))],
            };
        }
        ProfileMsg::Switch(name) if name == state.profiles.list.current => {}
        ProfileMsg::Switch(name) => {
            return vec![Effect::Backup(EffectBackup::SwitchProfile(name))];
        }
        ProfileMsg::AskDelete(name) => state.profiles.confirm_delete = Some(name),
        ProfileMsg::CancelDelete => state.profiles.confirm_delete = None,
        ProfileMsg::ConfirmDelete => {
            if let Some(name) = state.profiles.confirm_delete.take() {
                return vec![Effect::Backup(EffectBackup::DeleteProfile(name))];
            }
        }
        ProfileMsg::Changed(Err(e)) => {
            let text = label_args(
                &state.lang,
                "ui-modals-profile-change-failed",
                &[("error", &e)],
            );
            return failed(state, text);
        }
        ProfileMsg::Changed(Ok(_)) => {}
    }
    Vec::new()
}

/// The profile in use changed (or only the list did): close the vault when the settings changed and
/// reopen the profile's own last vault.
fn changed(state: &mut State, list: Profiles, app: AppSettings) -> Vec<Effect> {
    let switched = list.current != state.profiles.list.current;
    state.profiles = ProfileState {
        list,
        draft: String::new(),
        confirm_delete: None,
    };
    if !switched {
        return Vec::new();
    }
    state.vault = None;
    state.screen = Screen::Welcome;
    state.polling = false;
    state.home = None;
    state.editor = None;
    state.modal = None;
    crate::vault_ui::started(state, app, None)
}
