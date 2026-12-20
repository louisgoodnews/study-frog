//! The per-event changes of familiarity: decay over time, and the gain or loss of a rating or a view.

use super::*;

/// The familiarity left after the days between two moments, with a half-life that grows with the longest gap between ratings.
pub(super) fn decay(
    f: f32,
    (from, to): (UnixMs, UnixMs),
    longest_gap_days: f64,
    p: &FamParams,
) -> f32 {
    let days = (to.0 - from.0).max(0) as f64 / MS_PER_DAY;
    let half_life = f64::from(p.half_life_days).max(f64::from(p.gap_factor) * longest_gap_days);
    f * 0.5_f64.powf(days / half_life) as f32
}

/// `expected / actual`, kept between the bounds; 1 when either time is missing.
pub(super) fn speed(actual: Option<u32>, expected: Option<u32>, (lo, hi): (f32, f32)) -> f32 {
    match (actual, expected) {
        (Some(a), Some(e)) if a > 0 => (e as f32 / a as f32).clamp(lo, hi),
        _ => 1.0,
    }
}

/// Multiplier from the difficulty mark: easy items gain more, difficult items less.
pub(super) fn mark_factor(mark: Option<Difficulty>, p: &FamParams) -> f32 {
    match mark {
        Some(Difficulty::Easy) => p.mark_factors.0,
        Some(Difficulty::Difficult) => p.mark_factors.1,
        _ => 1.0,
    }
}

/// The share of a gain that counts at `at`: full when the exam is far off or past, down to the floor on the day of it.
pub(super) fn exam_share(at: UnixMs, exam: Option<UnixMs>, p: &FamParams) -> f32 {
    let Some(x) = exam.filter(|x| x.0 > at.0) else {
        return 1.0;
    };
    let (ramp, floor) = p.exam_ramp;
    let days_left = (x.0 - at.0) as f64 / MS_PER_DAY;
    floor + (1.0 - floor) * (days_left / f64::from(ramp)).min(1.0) as f32
}

/// The familiarity after an opened hint: a further share taken off, on top of the lowered rating (DEC-0091).
pub(super) fn hinted(f: f32, p: &FamParams) -> f32 {
    f - p.loss_hint * f
}

/// The familiarity after one rating: gains for Easy and Good, losses for Hard and Again.
pub(super) fn rated(f: f32, e: (Rating, f32, f32), p: &FamParams) -> f32 {
    let (rating, s, m) = e;
    match rating {
        Rating::Easy => f + p.gain_easy * (1.0 - f) * s * m,
        Rating::Good => f + p.gain_good * (1.0 - f) * s * m,
        Rating::Hard => f - p.loss_hard * f,
        Rating::Again => f - p.loss_again * f,
    }
}
