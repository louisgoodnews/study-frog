//! Choosing the guidance line shown after a Match Mode debrief.

use super::MatchDebrief;

/// Returns an informational guidance nudge for anti-farming or targeted remediation.
pub fn mastery_nudge(
    debrief: &MatchDebrief,
    has_due_or_weak_in_pool: bool,
) -> Option<&'static str> {
    if debrief.mastered_only_round && has_due_or_weak_in_pool {
        return Some(
            "This round covered mastered items only; switch to Due first to reinforce due or low-familiarity items.",
        );
    }
    if !debrief.missed_pair_ids.is_empty() {
        return Some("Drill the missed items below in active recall to build durable retention.");
    }
    None
}
