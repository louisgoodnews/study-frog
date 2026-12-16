//! What a finished rehearsal run contributes to a diary prompt: its study minutes, its stacks and its items.

use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_rehearsal::pacing::run_active_ms;
use studyfrog_rehearsal::reading::item_records;

use crate::run_state::RunView;
use crate::state::State;

/// Pre-filled duration in minutes from the rehearsal clock.
pub fn run_study_minutes(run: &RunView) -> u32 {
    let active_ms = run_active_ms(&run.events);
    let total_ms = run.events.last().map_or(0, |e| e.t_ms);
    let ms = if active_ms > 0 { active_ms } else { total_ms };
    let mins = ((f64::from(ms)) / 60_000.0).round() as u32;
    if mins == 0 && ms > 0 { 1 } else { mins }
}

/// Stacks rehearsed in this run, formatted as titles or ULIDs.
pub fn run_stacks(state: &State, run: &RunView) -> Vec<String> {
    let mut uids = run.session.run.plan.filter.stacks.clone();
    if uids.is_empty() {
        uids.clone_from(&state.rehearse.form.stacks);
    }
    uids.into_iter()
        .map(|uid| {
            state
                .vault
                .as_ref()
                .and_then(|v| v.overview.stacks.iter().find(|s| s.uid == uid))
                .map_or_else(|| format_ulid(uid), |s| s.title.clone())
        })
        .collect()
}

/// Items reviewed in this run.
pub fn reviewed_items(run: &RunView) -> Vec<Uid> {
    let mut items: Vec<Uid> = item_records(&run.events)
        .into_iter()
        .map(|r| r.item)
        .collect();
    if items.is_empty() {
        items.clone_from(&run.session.queue);
    }
    items
}
