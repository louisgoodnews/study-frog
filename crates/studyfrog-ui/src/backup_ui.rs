//! Backing up and restoring on the settings screen. Pure.
use crate::effect::EffectBackup;
use crate::effect::EffectVault;

use studyfrog_config::backup::Manifest;

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::state::{Notice, NoticeKind, State};

/// A backup picked for restoring.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chosen {
    /// The archive.
    pub path: String,
    /// What it holds.
    pub manifest: Manifest,
}

/// The backup section's state.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BackupState {
    /// Put the API keys in the next backup.
    pub include_keys: bool,
    /// A backup or restore is running.
    pub busy: bool,
    /// The backup waiting to be restored.
    pub chosen: Option<Chosen>,
    /// Replace the app settings with those of the backup.
    pub restore_settings: bool,
    /// What the last backup did, in words.
    pub last: Option<String>,
}

/// Messages of the backup section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupMsg {
    /// Include the keys or not.
    IncludeKeys(bool),
    /// Make a backup (asks where to put it).
    Start,
    /// The backup finished: what it did, or `None` when the user cancelled.
    Done(Result<Option<String>, String>),
    /// Choose a backup to restore.
    Choose,
    /// A backup was chosen (`None`: cancelled) and read.
    Chosen(Result<Option<Chosen>, String>),
    /// Restore the settings too or not.
    RestoreSettings(bool),
    /// Restore the chosen backup (asks for an empty folder).
    Restore,
    /// The restore finished: the new vault folder, or `None` when the user cancelled.
    Restored(Result<Option<String>, String>),
    /// Forget the chosen backup.
    Dismiss,
}

/// Shows the failure as an error notice and clears the busy flag.
fn failed(state: &mut State, key: &str, e: String) -> Vec<Effect> {
    state.backup.busy = false;
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text: label_args(&state.lang, key, &[("error", &e)]),
    });
    Vec::new()
}

/// Applies one backup message to the state in place and returns its effects.
pub fn apply(state: &mut State, msg: BackupMsg) -> Vec<Effect> {
    match msg {
        BackupMsg::IncludeKeys(on) => state.backup.include_keys = on,
        BackupMsg::RestoreSettings(on) => state.backup.restore_settings = on,
        BackupMsg::Dismiss => state.backup.chosen = None,
        BackupMsg::Start if state.backup.busy || state.vault.is_none() => {}
        BackupMsg::Start => {
            state.backup.busy = true;
            return vec![Effect::Backup(EffectBackup::Backup {
                include_keys: state.backup.include_keys,
            })];
        }
        BackupMsg::Done(Ok(last)) => {
            state.backup.busy = false;
            if last.is_some() {
                state.backup.last = last;
            }
        }
        BackupMsg::Done(Err(e)) => return failed(state, "ui-modals-backup-failed", e),
        BackupMsg::Choose => return vec![Effect::Backup(EffectBackup::ChooseBackup)],
        BackupMsg::Chosen(Ok(chosen)) => {
            if chosen.is_some() {
                state.backup.chosen = chosen;
            }
        }
        BackupMsg::Chosen(Err(e)) => return failed(state, "ui-modals-backup-unusable", e),
        BackupMsg::Restore => {
            let effect = match (&state.backup.chosen, state.backup.busy) {
                (Some(c), false) => Some(Effect::Backup(EffectBackup::Restore {
                    archive: c.path.clone(),
                    with_settings: state.backup.restore_settings,
                })),
                _ => None,
            };
            if let Some(effect) = effect {
                state.backup.busy = true;
                return vec![effect];
            }
        }
        BackupMsg::Restored(Ok(None)) => state.backup.busy = false,
        BackupMsg::Restored(Ok(Some(folder))) => {
            state.backup.busy = false;
            state.backup.chosen = None;
            state.backup.last = Some(label_args(
                &state.lang,
                "ui-modals-backup-restored",
                &[("folder", &folder)],
            ));
            return vec![Effect::Vault(EffectVault::OpenVault(folder))];
        }
        BackupMsg::Restored(Err(e)) => return failed(state, "ui-modals-backup-restore-failed", e),
    }
    Vec::new()
}

/// Handle the messages of the backup section. The state changes are applied in place by [`apply`].
pub fn update(state: &mut State, msg: BackupMsg) -> Vec<Effect> {
    apply(state, msg)
}
