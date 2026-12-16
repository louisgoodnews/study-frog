//! The figures of the memory, familiarity, calibration and cognitive tabs. Pure.

use serde_json::{Value, json};
use studyfrog_service::reports::ReportBundle;

/// Days of forecast a memory answer carries at most.
const FORECAST_DAYS: usize = 30;

/// The memory answer: the retention buckets, the answer latency and the forecast.
pub(super) fn memory(r: &ReportBundle) -> Value {
    let retention: Vec<Value> = r
        .retention
        .iter()
        .map(|b| {
            json!({
                "from_days": b.from_days,
                "to_days": (b.to_days != u32::MAX).then_some(b.to_days),
                "reviews": b.reviews, "recalled": b.recalled,
            })
        })
        .collect();
    let latency = r
        .latency
        .as_ref()
        .map(|l| json!({"n": l.n, "p50": l.p50, "p90": l.p90, "p95": l.p95}));
    let forecast: Vec<f32> = r.forecast.iter().take(FORECAST_DAYS).copied().collect();
    json!({"retention": retention, "latency": latency, "forecast": forecast})
}

/// The familiarity answer: the spread, the unscored count and the stack and subject counts.
pub(super) fn familiarity(r: &ReportBundle) -> Value {
    let f = &r.familiarity;
    json!({"spread": f.spread, "unscored": f.unscored, "stacks": f.stacks.len(), "subjects": f.subjects.len()})
}

/// The calibration answer: how well self-scores matched recall accuracy.
pub(super) fn calibration(r: &ReportBundle) -> Value {
    let c = &r.calibration;
    json!({
        "entries_used": c.entries_used, "reviews_evaluated": c.reviews_evaluated,
        "mean_self_score": c.mean_self_score, "mean_accuracy": c.mean_accuracy,
        "mean_familiarity": c.mean_familiarity, "delta": c.delta, "score": c.score,
        "bias": format!("{:?}", c.bias),
    })
}

/// The cognitive answer: the answer counts, timing, velocity and the weekly pass figure.
pub(super) fn cognitive(r: &ReportBundle) -> Value {
    let p = &r.cognitive;
    let calibration = p
        .calibration
        .map(|c| json!({"easy_share": c.easy_share, "in_time_share": c.in_time_share}));
    json!({
        "answers": p.answers, "timed": p.timed, "velocity": p.velocity,
        "calibration": calibration, "scored": p.scored,
        "weekly_pass": p.weekly_pass,
    })
}
