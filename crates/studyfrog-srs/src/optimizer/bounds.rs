//! Physical limits on the 21 FSRS parameters, and clamping weights into them.

use crate::params::DEFAULT_WEIGHTS;

/// Clamping lower bounds for each of the 21 FSRS parameters.
pub const PARAM_LOWER_BOUNDS: [f32; 21] = [
    0.01, 0.01, 0.01, 0.01, 1.0, 0.01, 0.01, 0.0, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.0,
    1.0, 0.0, 0.0, 0.0, 0.01,
];

/// Clamping upper bounds for each of the 21 FSRS parameters.
pub const PARAM_UPPER_BOUNDS: [f32; 21] = [
    100.0, 100.0, 100.0, 100.0, 10.0, 5.0, 5.0, 1.0, 5.0, 1.0, 5.0, 5.0, 1.0, 1.0, 5.0, 1.0, 10.0,
    5.0, 5.0, 1.0, 0.8,
];

/// Clamp weights into valid physical parameter intervals.
pub fn clamp_weights(w: &mut [f32; 21]) {
    for i in 0..21 {
        if w[i].is_nan() || w[i].is_infinite() {
            w[i] = DEFAULT_WEIGHTS[i];
        } else {
            w[i] = w[i].clamp(PARAM_LOWER_BOUNDS[i], PARAM_UPPER_BOUNDS[i]);
        }
    }
}
