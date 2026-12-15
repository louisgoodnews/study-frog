//! The fatigue report of every run, grouped by run and in order.

use super::*;

/// The fatigue report of the samples of every run (grouped by run, in order).
pub fn fatigue_report(samples: &[SessionSample]) -> FatigueReport {
    let all: Vec<&SessionSample> = samples.iter().collect();
    let by_time = fill(&TIME_EDGES_MIN, &all, minutes);
    let by_position = fill(&POSITION_EDGES, &all, |s| s.position);
    let first: Vec<&SessionSample> = all.iter().copied().filter(|s| minutes(s) < 10).collect();
    let baseline = fill(&[0], &first, |_| 0).pop().unwrap_or_default();
    let inflection = by_time
        .iter()
        .enumerate()
        .skip(2)
        .filter(|(_, b)| b.reviews >= MIN_PACE_REVIEWS)
        .find_map(|(i, b)| worse(b, &baseline).map(|w| (i, b.from, w)))
        .map(|(bucket, minutes, (drop, rise))| Inflection {
            bucket,
            minutes,
            items: items_before(&all, minutes * 60_000),
            recall_drop_points: drop,
            latency_rise: rise,
        });
    let mut runs: Vec<_> = samples.iter().map(|s| s.run).collect();
    runs.dedup();
    FatigueReport {
        by_time,
        by_position,
        baseline,
        sessions: runs.len() as u32,
        inflection,
    }
}
