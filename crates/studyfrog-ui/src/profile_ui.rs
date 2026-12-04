//! User profiles: each has its own settings (recent vaults, reading speed) and keys. Switching closes
//! the vault and opens the profile's own last vault. Pure.
use crate::effect::EffectBackup;

use studyfrog_config::profiles::{Profiles, name_problem};
use studyfrog_core::settings::AppSettings;

use crate::effect::Effect;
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

fn failed(state: &mut State, text: String) -> Vec<Effect> {
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text,
    });
    Vec::new()
}

/// Handle the profile messages. A finished switch opens the profile's vault by value; the rest are applied in place
/// by [`apply`].
pub fn update(state: State, msg: ProfileMsg) -> (State, Vec<Effect>) {
    match msg {
        ProfileMsg::Changed(Ok(both)) => {
            let (list, app) = *both;
            changed(state, list, app)
        }
        m => {
            let mut state = state;
            let fx = apply(&mut state, m);
            (state, fx)
        }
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
            return failed(state, format!("The profile change failed: {e}"));
        }
        ProfileMsg::Changed(Ok(_)) => {}
    }
    Vec::new()
}

/// The profile in use changed (or only the list did): close the vault when the settings changed and
/// reopen the profile's own last vault.
fn changed(state: State, list: Profiles, app: AppSettings) -> (State, Vec<Effect>) {
    let switched = list.current != state.profiles.list.current;
    let profiles = ProfileState {
        list,
        draft: String::new(),
        confirm_delete: None,
    };
    if !switched {
        return (State { profiles, ..state }, Vec::new());
    }
    let state = State {
        profiles,
        vault: None,
        screen: Screen::Welcome,
        polling: false,
        home: None,
        editor: None,
        modal: None,
        ..state
    };
    crate::vault_ui::started(state, app, None)
}
