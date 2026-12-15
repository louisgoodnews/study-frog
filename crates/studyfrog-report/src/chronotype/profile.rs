//! The profile: buckets, peak and trough windows, and the best and worst weekday.

use super::*;

/// The weekday with the best or worst recall among those with enough reviews.
fn extreme_weekday(days: &[ClockBucket], min: u32, best: bool) -> Option<usize> {
    let rated = days.iter().enumerate().filter(|(_, d)| d.reviews >= min);
    let key = |d: &ClockBucket| rate(d.reviews, d.recalled);
    if best {
        rated
            .max_by(|a, b| key(a.1).total_cmp(&key(b.1)))
            .map(|x| x.0)
    } else {
        rated
            .min_by(|a, b| key(a.1).total_cmp(&key(b.1)))
            .map(|x| x.0)
    }
}

/// The profile of `reviews` and `latencies`; buckets with fewer than `min_reviews` reviews are not
/// used for the peak, trough, best and worst day.
pub fn chronotype(
    reviews: &[TimedReview],
    latencies: &[TimedLatency],
    min_reviews: u32,
) -> ChronotypeReport {
    let (mut hours, mut days) = (
        vec![ClockBucket::default(); 24],
        vec![ClockBucket::default(); 7],
    );
    let (mut hour_ms, mut day_ms) = (vec![Vec::new(); 24], vec![Vec::new(); 7]);
    for r in reviews {
        add_review(&mut hours[local_hour(r.at_ms, r.offset_minutes)], r.rating);
        add_review(
            &mut days[local_weekday(r.at_ms, r.offset_minutes)],
            r.rating,
        );
    }
    for l in latencies {
        hour_ms[local_hour(l.at_ms, l.offset_minutes)].push(l.ms);
        day_ms[local_weekday(l.at_ms, l.offset_minutes)].push(l.ms);
    }
    hours
        .iter_mut()
        .zip(hour_ms.iter_mut())
        .for_each(|(b, m)| finish(b, m));
    days.iter_mut()
        .zip(day_ms.iter_mut())
        .for_each(|(b, m)| finish(b, m));
    let mut all: Vec<u32> = latencies.iter().map(|l| l.ms).collect();
    all.sort_unstable();
    let base = ChronotypeReport {
        hours,
        weekdays: days,
        overall_median_ms: percentile(&all, 50),
        ..ChronotypeReport::default()
    };
    with_windows(base, min_reviews)
}

/// The report with its peak, trough, best and worst weekday chosen anew for `min_reviews` (the
/// buckets stay as they are).
pub fn with_windows(r: ChronotypeReport, min_reviews: u32) -> ChronotypeReport {
    let fallback = r.overall_median_ms.unwrap_or(3_000);
    let windows: Vec<ClockWindow> = (0..24)
        .filter_map(|s| window(&r.hours, s, min_reviews))
        .collect();
    let by_score =
        |a: &&ClockWindow, b: &&ClockWindow| score(a, fallback).total_cmp(&score(b, fallback));
    let peak = windows.iter().max_by(by_score).copied();
    let trough = windows
        .iter()
        .filter(|w| peak.is_none_or(|p| !overlaps(&p, w)))
        .min_by(by_score)
        .copied();
    ChronotypeReport {
        best_weekday: extreme_weekday(&r.weekdays, min_reviews, true),
        worst_weekday: extreme_weekday(&r.weekdays, min_reviews, false),
        peak,
        trough,
        min_reviews,
        ..r
    }
}
