//! Debrief summary of a finished Survival session.

use super::types::{SurvivalDebrief, SurvivalSession};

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
