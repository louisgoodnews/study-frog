//! Helpers: days, ratings and values of a familiarity history.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

const DAY: i64 = 86_400_000;

pub(super) fn day(d: i64) -> UnixMs {
    UnixMs(d * DAY)
}

pub(super) fn rating(d: i64, r: Rating, s: f32) -> FamEvent {
    FamEvent::Rating {
        at: day(d),
        rating: r,
        answer_ms: Some(1000),
        expected_ms: Some((1000.0 * s) as u32),
    }
}

pub(super) fn value(events: &[FamEvent], now: i64, ctx: &FamContext) -> f32 {
    familiarity(events, day(now), ctx, &fam_params_default())
        .unwrap()
        .value
}

pub(super) fn plain() -> FamContext {
    FamContext::default()
}

pub(super) fn ten_reviews() -> Vec<FamEvent> {
    [
        (0, Good, 1.0),
        (2, Good, 1.0),
        (6, Easy, 1.5),
        (15, Good, 1.0),
        (40, Good, 1.0),
        (60, Good, 1.0),
    ]
    .map(|(d, r, s)| rating(d, r, s))
    .to_vec()
}
