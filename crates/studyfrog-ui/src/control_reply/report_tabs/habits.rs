//! The figures of the habits, leeches and workload tabs. Pure.

use serde_json::{Value, json};
use studyfrog_report::chronotype::ClockWindow;
use studyfrog_service::reports::ReportBundle;

use super::MAX_LIST;
use crate::state::State;

/// One clock window as JSON, or null when the window is absent.
fn window(w: Option<&ClockWindow>) -> Value {
    w.map(|w| {
        json!({"start_hour": w.start_hour, "hours": w.hours, "retention": w.retention,
               "median_ms": w.median_ms, "reviews": w.reviews})
    })
    .unwrap_or(Value::Null)
}

/// The habits answer: the peak and trough hours, the weekdays and the fatigue figures.
pub(super) fn habits(r: &ReportBundle) -> Value {
    let chrono = &r.analytics.chronotype;
    let fatigue = &r.analytics.fatigue;
    json!({
        "peak": window(chrono.peak.as_ref()),
        "trough": window(chrono.trough.as_ref()),
        "best_weekday": chrono.best_weekday,
        "worst_weekday": chrono.worst_weekday,
        "hour_reviews": chrono.hours.iter().map(|h| h.reviews).collect::<Vec<_>>(),
        "fatigue_sessions": fatigue.sessions,
        "fatigue_baseline_reviews": fatigue.baseline.reviews,
    })
}

/// The leeches answer: the leech count, the leeches listed at most `MAX_LIST`, and the pair count.
pub(super) fn leeches(r: &ReportBundle) -> Value {
    let a = &r.analytics;
    let items: Vec<Value> = a
        .leeches
        .iter()
        .take(MAX_LIST)
        .map(|l| {
            json!({
                "uid": crate::control_state::ulid(l.uid), "title": l.title, "folder": l.folder,
                "lapses": l.leech.lapses, "streak": l.leech.streak,
            })
        })
        .collect();
    json!({"count": a.leeches.len(), "items": items, "pairs": a.pairs.len()})
}

/// The workload answer: the forecast days within the chosen horizon, defaulting to 30 days.
pub(super) fn workload(state: &State, r: &ReportBundle) -> Value {
    let horizon = match state.explorer.horizon {
        0 => 30,
        h => usize::from(h),
    };
    let days: Vec<Value> = r
        .analytics
        .plan
        .forecast
        .iter()
        .take(horizon)
        .map(
            |d| json!({"new": d.new, "learning": d.learning, "young": d.young, "mature": d.mature}),
        )
        .collect();
    json!({
        "horizon_days": horizon, "days": days,
        "miss_probability": r.analytics.plan.miss_probability,
        "new_per_day": r.analytics.plan.new_per_day,
    })
}
