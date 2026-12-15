//! Judging one item against each signal, and recording the ones that apply.

use super::*;

/// The leech record of one item, or none when no signal applies.
pub(super) fn judge(i: &LeechInput, median: Option<u64>, r: &LeechRules) -> Option<LeechItem> {
    let (lapses, streak, reviews) = (
        lapses(&i.ratings),
        streak(&i.ratings),
        i.ratings.len() as u32,
    );
    let burden = median
        .filter(|m| *m > 0)
        .map(|m| i.total_ms as f32 / m as f32);
    let efficiency = i.stability.map(|s| s / reviews.max(1) as f32);
    let stagnant =
        reviews >= r.stagnant_reviews && i.stability.is_some_and(|s| s < r.stagnant_stability);
    let mut signals: Vec<(f32, LeechReason)> = Vec::new();
    if lapses >= r.min_lapses {
        signals.push((
            lapses as f32 / r.min_lapses as f32,
            LeechReason::RepeatedLapses,
        ));
    }
    if streak >= r.min_streak {
        signals.push((
            streak as f32 / r.min_streak as f32,
            LeechReason::StruggleStreak,
        ));
    }
    if let Some(b) = burden.filter(|b| *b >= r.burden_ratio) {
        signals.push((b / r.burden_ratio, LeechReason::HighLatencyBurden));
    }
    if stagnant {
        signals.push((1.0, LeechReason::StagnantStability));
    }
    if signals.is_empty() {
        return None;
    }
    signals.sort_by(|a, b| b.0.total_cmp(&a.0));
    Some(LeechItem {
        item: i.item,
        group: i.group,
        lapses,
        streak,
        reviews,
        time_burden: burden,
        efficiency,
        score: signals.iter().map(|s| s.0).sum(),
        reasons: signals.into_iter().map(|s| s.1).collect(),
    })
}
