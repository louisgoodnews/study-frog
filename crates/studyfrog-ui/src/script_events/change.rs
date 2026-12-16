//! The lifecycle events a change of state shows: a vault opened or closed, and a rehearsal run that has just finished.

use serde_json::json;
use studyfrog_core::run::{RunState, run_mode_name};

use crate::control_state::ulid;
use crate::state::State;

use super::types::{Probe, probe};
use super::{Lifecycle, event};

/// The events of a vault change: the vault that was closed and the one that was opened, when there were any.
fn vault_change(before: &Probe, after: &Probe) -> Vec<Lifecycle> {
    if before.vault == after.vault {
        return Vec::new();
    }
    let closed = before
        .vault
        .as_ref()
        .map(|root| event("vault_closed", json!({"root": root})));
    let opened = after
        .vault
        .as_ref()
        .map(|root| event("vault_opened", json!({"root": root})));
    closed.into_iter().chain(opened).collect()
}

/// The event of the run on screen when it has just finished, and did not finish before the change.
fn run_finished(before: &Probe, state: &State) -> Option<Lifecycle> {
    let run = state.rehearse.run.as_ref()?;
    let (uid, now) = (run.session.run.uid, run.session.run.state);
    let was = before.run.filter(|(u, _)| *u == uid).map(|(_, s)| s);
    if now != RunState::Finished || was == Some(RunState::Finished) {
        return None;
    }
    Some(event(
        "rehearsal_finished",
        json!({
            "run": ulid(uid), "mode": run_mode_name(run.session.run.mode),
            "items": run.session.queue.len(), "events": run.events.len(),
        }),
    ))
}

/// Events a change of state shows: a vault opened or closed, a run that has just finished.
pub fn from_change(before: &Probe, after: &State) -> Vec<Lifecycle> {
    let mut out = vault_change(before, &probe(after));
    out.extend(run_finished(before, after));
    out
}
