//! Bio recording UI state and pure update (`EPIC-078`, `STORY-0253`).
//!
//! Complies with Invariant P1 (zero inherent `impl` blocks) and P6 (`<= 250` LOC).

use studyfrog_core::bio::{BioEvent, BioKind, BioPromptTiming};
use studyfrog_service::bio::BioSnapshot;

use crate::effect::{Effect, EffectBrowse};
use crate::state::{Notice, NoticeKind, State};

/// Bio recording state held on [`State`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BioUiState {
    /// Latest loaded bio snapshot from SQLite.
    pub snapshot: Option<BioSnapshot>,
    /// Whether the snapshot load has been requested for the current vault.
    pub loaded: bool,
    /// When rehearsal should show lightweight bio check-in prompts (`STORY-0253`).
    pub timing: BioPromptTiming,
    /// Whether the current mid-run / post-run prompt was skipped/dismissed.
    pub dismissed: bool,
}

/// Bio recording messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BioMsg {
    /// Load bio timeline, summary, and correlations from SQLite.
    Load,
    /// Worker returned [`BioSnapshot`].
    Loaded(Result<BioSnapshotRef, String>),
    /// Quick-log a bio event (`ago_minutes` before now; optional sleep duration in minutes).
    LogQuick {
        /// Eat, Drink, or Sleep.
        kind: BioKind,
        /// Minutes ago (`0` = Just now).
        ago_minutes: u32,
        /// Optional sleep duration in minutes.
        duration_min: Option<u32>,
        /// Optional short label.
        label: Option<String>,
    },
    /// Worker finished recording a [`BioEvent`].
    Recorded(Result<BioEvent, String>),
    /// Delete a bio event by ULID string.
    Delete(String),
    /// Worker finished deleting a bio event.
    Deleted(Result<String, String>),
    /// Change prompt timing preference (`STORY-0253`).
    SetTiming(BioPromptTiming),
    /// Skip/dismiss the active mid-run or post-run bio prompt.
    DismissPrompt,
}

/// Wrapper keeping `BioMsg` `Eq`-compatible (wraps [`BioSnapshot`]).
#[derive(Debug, Clone, PartialEq)]
pub struct BioSnapshotRef(pub BioSnapshot);

impl Eq for BioSnapshotRef {}

/// Sets the state's notice to `text` of the given kind.
fn notice(state: &mut State, text: impl Into<String>, kind: NoticeKind) {
    state.notice = Some(Notice {
        kind,
        text: text.into(),
    });
}

/// Applies one [`BioMsg`] to [`State`] in place and returns its effects.
pub fn apply(state: &mut State, msg: BioMsg) -> Vec<Effect> {
    match msg {
        BioMsg::Load => {
            state.bio.loaded = true;
            vec![Effect::Browse(EffectBrowse::LoadBio)]
        }
        BioMsg::Loaded(Ok(snap)) => {
            state.bio.snapshot = Some(snap.0);
            state.bio.loaded = true;
            Vec::new()
        }
        BioMsg::Loaded(Err(e)) => {
            notice(state, e, NoticeKind::Error);
            Vec::new()
        }
        BioMsg::LogQuick {
            kind,
            ago_minutes,
            duration_min,
            label,
        } => vec![Effect::Browse(EffectBrowse::LogBio {
            kind,
            ago_minutes,
            duration_min,
            label,
        })],
        BioMsg::Recorded(Ok(_)) => {
            let msg =
                crate::model::ui_language::label(&state.lang, "games-bio-recorded").into_owned();
            notice(state, msg, NoticeKind::Info);
            vec![Effect::Browse(EffectBrowse::LoadBio)]
        }
        BioMsg::Recorded(Err(e)) => {
            notice(state, e, NoticeKind::Error);
            Vec::new()
        }
        BioMsg::Delete(uid) => vec![Effect::Browse(EffectBrowse::DeleteBio(uid))],
        BioMsg::Deleted(Ok(_)) => {
            let msg =
                crate::model::ui_language::label(&state.lang, "games-bio-removed").into_owned();
            notice(state, msg, NoticeKind::Info);
            vec![Effect::Browse(EffectBrowse::LoadBio)]
        }
        BioMsg::Deleted(Err(e)) => {
            notice(state, e, NoticeKind::Error);
            Vec::new()
        }
        BioMsg::SetTiming(timing) => {
            state.bio.timing = timing;
            state.bio.dismissed = false;
            Vec::new()
        }
        BioMsg::DismissPrompt => {
            state.bio.dismissed = true;
            Vec::new()
        }
    }
}

/// Apply one [`BioMsg`] to [`State`]. The changes are applied in place by [`apply`].
pub fn update(state: &mut State, msg: BioMsg) -> Vec<Effect> {
    apply(state, msg)
}
