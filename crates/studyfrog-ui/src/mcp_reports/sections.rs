//! The JSON of each report kind: the retention, forecast, familiarity, calibration, runs, latency and leeches
//! reports, and the one that picks a kind.
use serde_json::{Value, json};
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::reports::ReportBundle;

/// Retention by the gap since the previous review, with the true retention and the review count.
fn retention(b: &ReportBundle) -> Value {
    let buckets: Vec<Value> = b.retention.iter().map(|r| json!({
        "from_days": r.from_days, "to_days": r.to_days, "reviews": r.reviews, "recalled": r.recalled,
        "retention": (r.reviews > 0).then(|| f64::from(r.recalled) / f64::from(r.reviews)),
    })).collect();
    json!({"reviews": b.reviews, "buckets": buckets,
        "true_retention": crate::mcp_analytics::survival(&b.analytics.survival),
        "note": "Buckets: recall by the gap since the previous review, measured on the review history."})
}

/// The workload forecast over `days`, with the simulated future and its check against the history.
pub(super) fn forecast(b: &ReportBundle, days: usize) -> Value {
    let e = b.backtest.error;
    let mut v = crate::mcp_analytics::workload(&b.analytics, days);
    v["true_retention"] =
        crate::mcp_analytics::survival(&b.analytics.survival)["true_retention"].clone();
    v["backtest"] = json!({
        "of": "the simpler interval-growth forecast of the Reports screen, checked against the history",
        "simulated_history": b.backtest.simulated, "days": e.map(|e| e.days),
        "mae_per_day": e.map(|e| e.mae_per_day), "weekly_error": e.map(|e| e.weekly_error),
        "bias": e.map(|e| e.bias),
    });
    v["note"] = json!(
        "Each card's FSRS or SM-2 state carried forward in 16 seeded futures with the learner's ratings, missed days, new cards a day and per-stack pace; reviews and study minutes per day from today on, with stages and a P10-P90 band."
    );
    v
}

/// How familiar the items are, by tenth, with the stack and subject groups and the least familiar items.
fn familiarity(b: &ReportBundle) -> Value {
    let f = &b.familiarity;
    let group = |g: &studyfrog_service::fam_report::FamGroup| {
        json!({
            "name": g.name, "folder": g.folder, "percent": g.percent, "items": g.items,
            "least_familiar": g.least.iter().map(|r| json!({"id": format_ulid(r.uid), "title": r.title, "percent": r.percent, "drivers": r.drivers})).collect::<Vec<_>>(),
        })
    };
    json!({"spread_by_tenth": f.spread, "unscored": f.unscored,
        "stacks": f.stacks.iter().map(group).collect::<Vec<_>>(),
        "subjects": f.subjects.iter().map(group).collect::<Vec<_>>()})
}

/// How well the self-assessment matched the answers, by day.
fn calibration(b: &ReportBundle) -> Value {
    let c = &b.calibration;
    json!({
        "entries_used": c.entries_used, "reviews_evaluated": c.reviews_evaluated,
        "mean_self_score": c.mean_self_score, "mean_accuracy": c.mean_accuracy,
        "mean_familiarity": c.mean_familiarity, "delta": c.delta, "score": c.score,
        "bias": format!("{:?}", c.bias),
        "days": c.buckets.iter().map(|d| json!({"date": studyfrog_core::civil::format_date(d.date), "entries": d.entries, "reviews": d.reviews, "self_score": d.self_score, "accuracy": d.accuracy, "gap": d.gap})).collect::<Vec<_>>(),
    })
}

/// The recent study runs.
fn runs(b: &ReportBundle) -> Value {
    let list: Vec<Value> = b
        .runs
        .iter()
        .map(|r| {
            json!({
                "id": format_ulid(r.uid), "mode": format!("{:?}", r.mode).to_lowercase(),
                "pacing": format!("{:?}", r.pacing), "state": r.state, "started_ms": r.started_ms,
                "rated": r.rated, "skipped": r.skipped, "active_ms": r.used_ms,
            })
        })
        .collect();
    json!({"runs": list})
}

/// Answer latency: the overall statistics, a histogram, and the statistics per difficulty and mark.
fn latency(b: &ReportBundle) -> Value {
    let stats = |s: &studyfrog_report::latency::LatencyStats| json!({"n": s.n, "p50_ms": s.p50, "p90_ms": s.p90, "p95_ms": s.p95, "max_ms": s.max});
    let by_mark: Vec<Value> = b
        .by_mark
        .iter()
        .map(|m| {
            json!({
                "mark": m.mark.map(|d| format!("{d:?}").to_lowercase()), "stats": stats(&m.stats),
            })
        })
        .collect();
    json!({"all": b.latency.as_ref().map(stats), "histogram": b.histogram, "by_difficulty_mark": by_mark})
}

/// The report `kind` as JSON, or `None` for a kind there is none of.
pub(super) fn report_json(b: &ReportBundle, kind: &str) -> Option<Value> {
    Some(match kind {
        "retention" => retention(b),
        "forecast" => forecast(b, b.forecast.len()),
        "familiarity" => familiarity(b),
        "calibration" => calibration(b),
        "runs" => runs(b),
        "latency" => latency(b),
        "leeches" => crate::mcp_analytics::leeches(&b.analytics),
        _ => return None,
    })
}
