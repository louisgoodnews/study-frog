//! Where fatigue sets in: a bucket worse than the first ten minutes, and the items rated before it.

use super::*;

/// How much a bucket has worsened against the baseline, as recall points and a latency rise; none when neither reaches its threshold.
pub(super) fn worse(b: &PaceBucket, base: &PaceBucket) -> Option<(f32, f32)> {
    let drop = (pace_rate(base)? - pace_rate(b)?) * 100.0;
    let rise = match (b.median_ms, base.median_ms) {
        (Some(m), Some(m0)) if m0 > 0 => m as f32 / m0 as f32 - 1.0,
        _ => 0.0,
    };
    (drop >= RECALL_DROP_POINTS || rise >= LATENCY_RISE).then_some((drop, rise))
}

/// The typical number of items rated in a run before it reached `cap_ms`, over the runs that did reach it.
pub(super) fn items_before(samples: &[&SessionSample], cap_ms: u32) -> Option<u32> {
    let mut runs: Vec<(studyfrog_core::uid::Uid, u32, bool)> = Vec::new();
    for s in samples {
        if runs.last().is_none_or(|r| r.0 != s.run) {
            runs.push((s.run, 0, false));
        }
        if let Some(r) = runs.last_mut() {
            r.1 += u32::from(s.active_ms < cap_ms);
            r.2 |= s.active_ms >= cap_ms;
        }
    }
    let mut counts: Vec<u32> = runs.iter().filter(|r| r.2).map(|r| r.1).collect();
    counts.sort_unstable();
    percentile(&counts, 50)
}
