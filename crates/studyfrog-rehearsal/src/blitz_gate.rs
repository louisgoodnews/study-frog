//! Guardrail G2 eligibility check for timed `Blitz` modes (`SG-RISK-02`, `EPIC-079`).
//!
//! Timed rapid-fire `Blitz` runs are restricted to consolidating/familiar items (`Learned`)
//! so unseen `New` items are never subjected to speed pressure without pretraining.

/// Result of checking whether a pool is eligible for timed `Blitz` play.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlitzEligibility {
    /// Pool has enough learned items (`learned_count`) to run `Blitz`.
    Allowed {
        /// Number of non-new items eligible for `Blitz`.
        learned_count: usize,
        /// Number of unseen `New` items excluded by Guardrail G2.
        excluded_new_count: usize,
    },
    /// Pool has too few learned items; recommend Initial Learning (`Encode`) or `DueFirst` drill.
    Refused {
        /// Human-readable reason explaining the G2 cognitive-load guard.
        reason: String,
    },
}

/// Minimum number of learned items required to launch a `Blitz` round.
pub const MIN_BLITZ_ITEMS: usize = 2;

/// Check whether `Blitz` is permitted given counts of `New` vs. `Learned` items.
pub fn check_blitz_eligibility(new_count: usize, learned_count: usize) -> BlitzEligibility {
    if learned_count < MIN_BLITZ_ITEMS {
        return BlitzEligibility::Refused {
            reason: format!(
                "Blitz requires at least {MIN_BLITZ_ITEMS} already-learned items ({learned_count} learned, {new_count} new). Use Initial Learning first."
            ),
        };
    }
    BlitzEligibility::Allowed {
        learned_count,
        excluded_new_count: new_count,
    }
}
