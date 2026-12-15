//! Adding one review's outcome to a count, and finding the bin of a value.

use super::*;

/// Adds one review's outcome to a count.
pub(super) fn add(c: &mut RateCount, recalled: bool, predicted: f32, ratio: f32) {
    c.reviews += 1;
    c.recalled += u32::from(recalled);
    c.predicted_sum += predicted;
    c.ratio_sum += ratio;
}

/// The index of the last edge at or below `x`, or the first bin when `x` is below them all.
pub(super) fn edge_index(edges: &[f32], x: f32) -> usize {
    edges.iter().rposition(|e| x >= *e).unwrap_or(0)
}
