//! Counting an item's lapses and its closing streak of struggles.

use super::*;

/// Again ratings after the first review.
pub(super) fn lapses(r: &[Rating]) -> u32 {
    r.iter().skip(1).filter(|x| **x == Rating::Again).count() as u32
}

/// Hard or Again ratings in a row at the end of the history.
pub(super) fn streak(r: &[Rating]) -> u32 {
    r.iter()
        .rev()
        .take_while(|x| matches!(x, Rating::Again | Rating::Hard))
        .count() as u32
}
