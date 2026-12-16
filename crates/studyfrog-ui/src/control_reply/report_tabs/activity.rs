//! The figures of the performance, runs and bio tabs. Pure.

use serde_json::{Value, json};
use studyfrog_service::reports::ReportBundle;

use super::MAX_LIST;
use crate::state::State;

/// The performance answer: review counts, the rating split and the timing totals.
pub(super) fn performance(state: &State) -> Value {
    let Some(data) = state.explorer.data.as_ref() else {
        return Value::Null;
    };
    let p = &data.perf;
    json!({
        "reviews": p.reviews, "items": p.items,
        "ratings": {"again": p.ratings[0], "hard": p.ratings[1], "good": p.ratings[2], "easy": p.ratings[3]},
        "median_ms": p.median_ms, "total_ms": p.total_ms, "last_ms": p.last_ms,
    })
}

/// The runs answer: the run count and the latest runs, at most `MAX_LIST`.
pub(super) fn runs(r: &ReportBundle) -> Value {
    let latest: Vec<Value> = r
        .runs
        .iter()
        .take(MAX_LIST)
        .map(|run| {
            json!({
                "uid": crate::control_state::ulid(run.uid), "mode": format!("{:?}", run.mode),
                "pacing": format!("{:?}", run.pacing), "state": run.state,
                "started_ms": run.started_ms, "rated": run.rated,
                "skipped": run.skipped, "used_ms": run.used_ms,
            })
        })
        .collect();
    json!({"count": r.runs.len(), "latest": latest})
}

/// The bio answer: the event count and the 24-hour summary, or null when no snapshot is loaded.
pub(super) fn bio(state: &State) -> Value {
    let Some(snap) = state.bio.snapshot.as_ref() else {
        return Value::Null;
    };
    json!({
        "events_count": snap.events.len(),
        "drink_count_24h": snap.summary.drink_count_24h,
        "eat_count_24h": snap.summary.eat_count_24h,
        "sleep_minutes_24h": snap.summary.sleep_minutes_24h,
    })
}
