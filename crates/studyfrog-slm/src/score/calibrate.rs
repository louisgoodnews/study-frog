//! Calibration: stretch a raw cosine so that each runtime's pivot lands on the same score.

/// Stretch a cosine similarity so that `pivot` becomes 0.7, 0 stays 0 and 1 stays 1 (two straight
/// pieces). Monotone, so the order of answers never changes.
pub fn calibrate(cosine: f32, pivot: f32) -> f32 {
    let (c, p) = (cosine.clamp(0.0, 1.0), pivot.clamp(0.05, 0.95));
    if c <= p {
        c / p * 0.7
    } else {
        0.7 + (c - p) / (1.0 - p) * 0.3
    }
}
