//! Pure bio summary and review-performance correlation analytics (`EPIC-078`, `STORY-0253`).
//!
//! Complies with Invariant P1 (zero inherent `impl` blocks).

use studyfrog_core::bio::{BioEvent, BioKind};

const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 86_400_000;
const HYDRATION_WINDOW_MS: i64 = 3 * HOUR_MS;
const MEAL_WINDOW_MS: i64 = 5 * HOUR_MS;

/// Rolling 24-hour and most-recent summary of logged bio events.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BioSummary {
    /// Timestamp of most recent `Eat` event, if any.
    pub last_eat_ms: Option<i64>,
    /// Timestamp of most recent `Drink` event, if any.
    pub last_drink_ms: Option<i64>,
    /// Timestamp of most recent `Sleep` event, if any.
    pub last_sleep_ms: Option<i64>,
    /// Duration (minutes) of the most recent `Sleep` window (`end_ms - at_ms`), if recorded.
    pub last_sleep_minutes: Option<u32>,
    /// Number of meals/snacks logged in the last 24 hours.
    pub eat_count_24h: usize,
    /// Number of drinks logged in the last 24 hours.
    pub drink_count_24h: usize,
    /// Total sleep minutes logged in the last 24 hours.
    pub sleep_minutes_24h: u32,
    /// Total bio events inspected.
    pub total_events: usize,
}

/// One review observation for bio correlation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BioReviewPoint {
    /// Review timestamp in milliseconds.
    pub at_ms: i64,
    /// Whether recall succeeded (`Hard`/`Good`/`Easy`).
    pub recalled: bool,
    /// Answer latency in milliseconds.
    pub latency_ms: u64,
}

/// Accuracy comparison split by recent hydration and meal timing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BioCorrelation {
    /// Recall accuracy (`0.0..=1.0`) within 3h after a `Drink` event.
    pub hydrated_accuracy: Option<f64>,
    /// Recall accuracy (`0.0..=1.0`) when no `Drink` was logged in the preceding 3h.
    pub dehydrated_accuracy: Option<f64>,
    /// Recall accuracy (`0.0..=1.0`) within 5h after an `Eat` event.
    pub fed_accuracy: Option<f64>,
    /// Recall accuracy (`0.0..=1.0`) when no `Eat` was logged in the preceding 5h.
    pub unfed_accuracy: Option<f64>,
    /// Sample count in `hydrated` bucket.
    pub hydrated_count: usize,
    /// Sample count in `dehydrated` bucket.
    pub dehydrated_count: usize,
    /// Sample count in `fed` bucket.
    pub fed_count: usize,
    /// Sample count in `unfed` bucket.
    pub unfed_count: usize,
}

/// Compute [`BioSummary`] from `events` relative to `now_ms`.
pub fn summarize_bio(events: &[BioEvent], now_ms: i64) -> BioSummary {
    let cutoff_24h = now_ms - DAY_MS;
    let mut s = BioSummary {
        total_events: events.len(),
        ..BioSummary::default()
    };

    for ev in events {
        let t = ev.at_ms.0;
        let recent = t >= cutoff_24h && t <= now_ms;
        match ev.kind {
            BioKind::Eat => {
                if s.last_eat_ms.is_none_or(|prev| t > prev) {
                    s.last_eat_ms = Some(t);
                }
                if recent {
                    s.eat_count_24h += 1;
                }
            }
            BioKind::Drink => {
                if s.last_drink_ms.is_none_or(|prev| t > prev) {
                    s.last_drink_ms = Some(t);
                }
                if recent {
                    s.drink_count_24h += 1;
                }
            }
            BioKind::Sleep => {
                let dur_min = ev.end_ms.map(|end| ((end.0 - t).max(0) / 60_000) as u32);
                if s.last_sleep_ms.is_none_or(|prev| t > prev) {
                    s.last_sleep_ms = Some(t);
                    s.last_sleep_minutes = dur_min;
                }
                if recent {
                    s.sleep_minutes_24h = s.sleep_minutes_24h.saturating_add(dur_min.unwrap_or(0));
                }
            }
        }
    }
    s
}

/// Return `true` if `kind` has not been logged within `cooldown_ms` before `now_ms`.
pub fn should_prompt_kind(
    events: &[BioEvent],
    kind: BioKind,
    now_ms: i64,
    cooldown_ms: i64,
) -> bool {
    let cutoff = now_ms - cooldown_ms.max(0);
    !events
        .iter()
        .any(|e| e.kind == kind && e.at_ms.0 >= cutoff && e.at_ms.0 <= now_ms)
}

/// Correlate review accuracy against preceding `Drink` (3h) and `Eat` (5h) windows.
pub fn correlate_bio_with_reviews(
    events: &[BioEvent],
    reviews: &[BioReviewPoint],
) -> BioCorrelation {
    let (mut h_ok, mut h_n) = (0usize, 0usize);
    let (mut d_ok, mut d_n) = (0usize, 0usize);
    let (mut f_ok, mut f_n) = (0usize, 0usize);
    let (mut u_ok, mut u_n) = (0usize, 0usize);

    for rev in reviews {
        let hydrated = events.iter().any(|e| {
            e.kind == BioKind::Drink
                && e.at_ms.0 <= rev.at_ms
                && (rev.at_ms - e.at_ms.0) <= HYDRATION_WINDOW_MS
        });
        if hydrated {
            h_n += 1;
            if rev.recalled {
                h_ok += 1;
            }
        } else {
            d_n += 1;
            if rev.recalled {
                d_ok += 1;
            }
        }

        let fed = events.iter().any(|e| {
            e.kind == BioKind::Eat
                && e.at_ms.0 <= rev.at_ms
                && (rev.at_ms - e.at_ms.0) <= MEAL_WINDOW_MS
        });
        if fed {
            f_n += 1;
            if rev.recalled {
                f_ok += 1;
            }
        } else {
            u_n += 1;
            if rev.recalled {
                u_ok += 1;
            }
        }
    }

    let ratio = |ok: usize, n: usize| -> Option<f64> {
        if n == 0 {
            None
        } else {
            Some(ok as f64 / n as f64)
        }
    };
    BioCorrelation {
        hydrated_accuracy: ratio(h_ok, h_n),
        dehydrated_accuracy: ratio(d_ok, d_n),
        fed_accuracy: ratio(f_ok, f_n),
        unfed_accuracy: ratio(u_ok, u_n),
        hydrated_count: h_n,
        dehydrated_count: d_n,
        fed_count: f_n,
        unfed_count: u_n,
    }
}
