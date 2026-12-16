//! The types of the lifecycle events, and of the probe that is compared before and after a change.

use serde_json::Value;
use studyfrog_core::run::RunState;
use studyfrog_core::uid::Uid;

use crate::state::State;

/// Every kind of lifecycle event, in the order the help lists them.
pub const EVENT_KINDS: &[&str] = &[
    "vault_opened",
    "vault_closed",
    "item_created",
    "item_saved",
    "item_deleted",
    "rehearsal_started",
    "rehearsal_stepped",
    "rehearsal_finished",
    "exam_finished",
    "diary_entry_saved",
    "import_finished",
    "backup_created",
    "focus_block_finished",
    "script_finished",
];

/// One event: its kind and what it is about.
#[derive(Debug, Clone, PartialEq)]
pub struct Lifecycle {
    /// One of [`EVENT_KINDS`].
    pub kind: &'static str,
    /// Details (ids, paths, counts).
    pub data: Value,
}

/// What is compared before and after a change: the open vault and the run on screen.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Probe {
    /// The open vault's folder.
    pub vault: Option<String>,
    /// The run's id and lifecycle state.
    pub run: Option<(Uid, RunState)>,
}

/// The probe of `state`.
pub fn probe(state: &State) -> Probe {
    Probe {
        vault: state.vault.as_ref().map(|v| v.root.clone()),
        run: state
            .rehearse
            .run
            .as_ref()
            .map(|r| (r.session.run.uid, r.session.run.state)),
    }
}
