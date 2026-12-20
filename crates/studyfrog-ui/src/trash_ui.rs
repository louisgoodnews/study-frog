//! The trash section of the settings screen (STORY-0327): lists the trashed items with the days left, and
//! restores one, deletes one for good, or empties the trash after a confirmation.

use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, State};
use studyfrog_service::session::VaultInfo;

/// One trashed deletion as the section shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrashRow {
    /// The entry's id, which the restore and delete actions name.
    pub id: String,
    /// The vault-relative paths the deletion removed, joined for display.
    pub paths: String,
    /// The deletion date as `YYYY-MM-DD`.
    pub deleted: String,
    /// Whole days left before the entry expires.
    pub days_left: u64,
}

/// The trash section's state.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TrashState {
    /// The entries, newest first; `None` until they are read, and again after each change.
    pub rows: Option<Vec<TrashRow>>,
    /// The empty-trash confirmation is showing.
    pub asking_empty: bool,
}

/// Messages of the trash section.
#[derive(Debug, Clone, PartialEq)]
pub enum TrashMsg {
    /// Read the trash.
    Refresh,
    /// The trash was read: its rows, or why it could not be read.
    Listed(Result<Vec<TrashRow>, String>),
    /// Put back the entry with this id.
    Restore(String),
    /// Delete the entry with this id for good.
    DeleteForever(String),
    /// Show or hide the empty-trash confirmation.
    AskEmpty(bool),
    /// Delete everything in the trash for good.
    Empty,
    /// A change finished: the vault after it, or why it failed.
    Changed(Result<Box<VaultInfo>, String>),
}

/// Work the trash section needs the service to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrashEffect {
    /// Read the trash of the open vault.
    Load,
    /// Put back the entry with this id.
    Restore(String),
    /// Delete the entry with this id for good.
    DeleteForever(String),
    /// Delete every entry for good.
    Empty,
}

/// Shows why a trash action failed, as an error notice.
fn failed(state: &mut State, error: String) -> Vec<Effect> {
    let text = crate::model::ui_language::label_args(
        &state.lang,
        "trash-failed",
        &[("error", error.as_str())],
    );
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text,
    });
    Vec::new()
}

/// Applies one trash message to the state and returns its effects.
pub fn update(state: &mut State, msg: TrashMsg) -> Vec<Effect> {
    match msg {
        TrashMsg::Refresh => return vec![Effect::Trash(TrashEffect::Load)],
        TrashMsg::Listed(Ok(rows)) => state.trash.rows = Some(rows),
        TrashMsg::Listed(Err(e)) => {
            state.trash.rows = Some(Vec::new());
            return failed(state, e);
        }
        TrashMsg::Restore(id) => return vec![Effect::Trash(TrashEffect::Restore(id))],
        TrashMsg::DeleteForever(id) => return vec![Effect::Trash(TrashEffect::DeleteForever(id))],
        TrashMsg::AskEmpty(on) => state.trash.asking_empty = on,
        TrashMsg::Empty => {
            state.trash.asking_empty = false;
            return vec![Effect::Trash(TrashEffect::Empty)];
        }
        TrashMsg::Changed(Ok(info)) => {
            state.vault = Some(*info);
            state.library.stale = true;
            state.trash.rows = None;
        }
        TrashMsg::Changed(Err(e)) => {
            state.trash.rows = None;
            return failed(state, e);
        }
    }
    Vec::new()
}
