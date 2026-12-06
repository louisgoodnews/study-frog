//! Run transitions of a Survival session: start, reveal and rate an item.

use super::types::{DEFAULT_HEARTS, SurvivalItem, SurvivalOutcome, SurvivalSession};

/// Create a new Survival session with `DEFAULT_HEARTS`.
pub fn new_survival_session(items: Vec<SurvivalItem>) -> SurvivalSession {
    let outcome = if items.is_empty() {
        SurvivalOutcome::Cleared
    } else {
        SurvivalOutcome::Active
    };
    SurvivalSession {
        items,
        index: 0,
        hearts: DEFAULT_HEARTS,
        streak: 0,
        best_streak: 0,
        correct_count: 0,
        revealed: false,
        outcome,
        missed_uids: Vec::new(),
    }
}

/// Current active item, if the run is still `Active`.
pub fn current_survival_item(s: &SurvivalSession) -> Option<&SurvivalItem> {
    if s.outcome != SurvivalOutcome::Active {
        return None;
    }
    s.items.get(s.index)
}

/// Reveal the answer for the current Survival item.
pub fn reveal_survival(s: &SurvivalSession) -> SurvivalSession {
    if s.outcome != SurvivalOutcome::Active {
        return s.clone();
    }
    let mut next = s.clone();
    next.revealed = true;
    next
}

/// Record whether the learner recalled the current item, updating hearts/streak/outcome.
pub fn rate_survival(s: &SurvivalSession, correct: bool) -> SurvivalSession {
    if s.outcome != SurvivalOutcome::Active {
        return s.clone();
    }
    let mut next = s.clone();
    if correct {
        next.correct_count += 1;
        next.streak += 1;
        next.best_streak = next.best_streak.max(next.streak);
    } else {
        next.streak = 0;
        next.hearts = next.hearts.saturating_sub(1);
        if let Some(item) = s.items.get(s.index)
            && !next.missed_uids.contains(&item.uid)
        {
            next.missed_uids.push(item.uid);
        }
    }
    next.index += 1;
    next.revealed = false;
    next.outcome = if next.hearts == 0 {
        SurvivalOutcome::OutOfHearts
    } else if next.index >= next.items.len() {
        SurvivalOutcome::Cleared
    } else {
        SurvivalOutcome::Active
    };
    next
}
