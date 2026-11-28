//! Sequence / Ordering game state machine (`EPIC-079`).
//!
//! Learners reorder a shuffled sequence of items/steps back into their canonical order
//! (e.g. stack/lesson progression or numbered process steps) and receive per-slot feedback.

use studyfrog_core::uid::Uid;

/// One step/item in a Sequence ordering round.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceStep {
    /// Vault item identifier.
    pub uid: Uid,
    /// Display label.
    pub label: String,
    /// Canonical 0-based position in the true sequence.
    pub target_pos: usize,
    /// Whether this item is due or weak.
    pub is_due_or_weak: bool,
}

/// Pure state of a Sequence ordering round.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceSession {
    /// Current user-arranged order of steps.
    pub current: Vec<SequenceStep>,
    /// Number of swaps/moves performed.
    pub moves: u32,
    /// Whether the learner has submitted and checked the order.
    pub submitted: bool,
}

/// Debrief summary after submitting a Sequence round.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceDebrief {
    /// Total steps in the sequence.
    pub total: usize,
    /// Count of steps placed in their exact canonical position.
    pub exact_matches: usize,
    /// Accuracy percentage (`0..=100`).
    pub accuracy_pct: u8,
    /// Moves taken.
    pub moves: u32,
    /// UIDs of items that were out of position, for 1-click drill.
    pub missed_uids: Vec<Uid>,
    /// Labels of out-of-position steps.
    pub missed_labels: Vec<String>,
}

/// Create a new Sequence session from an initial (typically shuffled) order.
pub fn new_sequence_session(steps: Vec<SequenceStep>) -> SequenceSession {
    let submitted = steps.is_empty();
    SequenceSession {
        current: steps,
        moves: 0,
        submitted,
    }
}

/// Swap two positions `a` and `b` in the sequence (no-op if out of bounds, equal, or submitted).
pub fn swap_sequence(s: &SequenceSession, a: usize, b: usize) -> SequenceSession {
    if s.submitted || a == b || a >= s.current.len() || b >= s.current.len() {
        return s.clone();
    }
    let mut next = s.clone();
    next.current.swap(a, b);
    next.moves += 1;
    next
}

/// Submit the current arrangement for grading and debrief.
pub fn submit_sequence(s: &SequenceSession) -> SequenceSession {
    let mut next = s.clone();
    next.submitted = true;
    next
}

/// Build the debrief summary comparing `current` positions against `target_pos`.
pub fn sequence_debrief(s: &SequenceSession) -> SequenceDebrief {
    let total = s.current.len();
    let mut exact_matches: usize = 0;
    let mut missed_uids = Vec::new();
    let mut missed_labels = Vec::new();
    for (idx, step) in s.current.iter().enumerate() {
        if step.target_pos == idx {
            exact_matches += 1;
        } else {
            if !missed_uids.contains(&step.uid) {
                missed_uids.push(step.uid);
            }
            missed_labels.push(step.label.clone());
        }
    }
    let accuracy_pct = (exact_matches * 100).checked_div(total).unwrap_or(100) as u8;
    SequenceDebrief {
        total,
        exact_matches,
        accuracy_pct,
        moves: s.moves,
        missed_uids,
        missed_labels,
    }
}
