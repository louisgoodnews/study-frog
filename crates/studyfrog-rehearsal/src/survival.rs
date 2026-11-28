//! Survival / 3-Heart Streak Run state machine (`EPIC-079`, `SG-FW-04`).
//!
//! Items are ordered by due/familiarity priority (`DueFirst` / `LeastFamiliar`) and escalate
//! across the run. Three misses end the run early and surface missed `Uid`s for targeted drill.

use studyfrog_core::uid::Uid;

/// Default starting hearts in a Survival run.
pub const DEFAULT_HEARTS: u8 = 3;

/// One item in a Survival run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurvivalItem {
    /// Vault item identifier.
    pub uid: Uid,
    /// Display title.
    pub title: String,
    /// Prompt or front text.
    pub prompt: String,
    /// Reference answer or back text.
    pub answer: String,
    /// Whether this item is due or weak/unfamiliar (`SG-RISK-03`).
    pub is_due_or_weak: bool,
}

/// Outcome of a Survival run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurvivalOutcome {
    /// Run is still active.
    Active,
    /// All items cleared with at least one heart remaining.
    Cleared,
    /// All hearts lost.
    OutOfHearts,
}

/// Pure state of a Survival run (`PracticeOnly`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurvivalSession {
    /// Ordered items in the run.
    pub items: Vec<SurvivalItem>,
    /// Current item index.
    pub index: usize,
    /// Remaining hearts.
    pub hearts: u8,
    /// Current consecutive correct streak.
    pub streak: u32,
    /// Best streak achieved in this run.
    pub best_streak: u32,
    /// Number of items answered correctly.
    pub correct_count: usize,
    /// Whether the current item's answer is revealed.
    pub revealed: bool,
    /// Outcome status.
    pub outcome: SurvivalOutcome,
    /// Missed item UIDs (deduplicated) for post-round targeted drill.
    pub missed_uids: Vec<Uid>,
}

/// Structured post-round debrief (`SG-MECH-04`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurvivalDebrief {
    /// Accuracy percentage (`0..=100`).
    pub accuracy_pct: u8,
    /// Total items answered.
    pub answered: usize,
    /// Best streak achieved.
    pub best_streak: u32,
    /// Share of items in the round that were due or weak.
    pub due_or_weak_count: usize,
    /// Missed item UIDs ready for 1-click drill.
    pub missed_uids: Vec<Uid>,
    /// Missed item titles paired with `missed_uids`.
    pub missed_titles: Vec<String>,
}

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

/// Build the mastery-first debrief summary for a finished Survival session.
pub fn survival_debrief(s: &SurvivalSession) -> SurvivalDebrief {
    let answered = s.index.min(s.items.len());
    let accuracy_pct = (s.correct_count * 100).checked_div(answered).unwrap_or(100) as u8;
    let due_or_weak_count = s.items.iter().filter(|i| i.is_due_or_weak).count();
    let missed_titles = s
        .missed_uids
        .iter()
        .filter_map(|uid| {
            s.items
                .iter()
                .find(|i| i.uid == *uid)
                .map(|i| i.title.clone())
        })
        .collect();
    SurvivalDebrief {
        accuracy_pct,
        answered,
        best_streak: s.best_streak,
        due_or_weak_count,
        missed_uids: s.missed_uids.clone(),
        missed_titles,
    }
}
