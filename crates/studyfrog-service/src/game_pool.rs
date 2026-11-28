//! Vault loaders for EPIC-079 due-prioritized game modes (`Survival`, `Sequence`, `Quiz Grid`, `Blitz` guard).
//!
//! Built on `match_entries` so all items preserve `Uid` and default to `DueFirst` / `LeastFamiliar`.

use studyfrog_core::time::UnixMs;
use studyfrog_rehearsal::blitz_gate::{BlitzEligibility, check_blitz_eligibility};
use studyfrog_rehearsal::match_debrief::is_due_or_weak;
use studyfrog_rehearsal::quiz_grid::{CellStatus, QuizCell};
use studyfrog_rehearsal::sequence::SequenceStep;
use studyfrog_rehearsal::survival::SurvivalItem;

use crate::library_rows::load_library_rows;
use crate::match_entries::load_match_entries;
use crate::match_pairs::{MatchFilter, MatchPairRequest, in_scope, next_xorshift64};
use crate::session::{ServiceError, VaultSession};

/// Load `DueFirst`-ordered `SurvivalItem`s for a Survival (3-heart) round.
pub fn load_survival_items(
    session: &VaultSession,
    stack_folder: Option<&str>,
    now: UnixMs,
    limit: usize,
) -> Result<Vec<SurvivalItem>, ServiceError> {
    let req = MatchPairRequest {
        stack_folder: stack_folder.map(str::to_owned),
        filter: MatchFilter::DueFirst,
        now,
    };
    let pool = load_match_entries(session, &req)?;
    let cap = limit.max(1);
    let items = pool
        .entries
        .into_iter()
        .take(cap)
        .map(|e| SurvivalItem {
            uid: e.uid,
            title: e.prompt.clone(),
            prompt: e.prompt,
            answer: e.answer,
            is_due_or_weak: is_due_or_weak(e.is_due, e.familiarity),
        })
        .collect();
    Ok(items)
}

/// Load shuffled `SequenceStep`s from `DueFirst` vault entries (canonical order = sorted pool order).
pub fn load_sequence_steps(
    session: &VaultSession,
    stack_folder: Option<&str>,
    now: UnixMs,
    limit: usize,
    seed: u64,
) -> Result<Vec<SequenceStep>, ServiceError> {
    let req = MatchPairRequest {
        stack_folder: stack_folder.map(str::to_owned),
        filter: MatchFilter::DueFirst,
        now,
    };
    let pool = load_match_entries(session, &req)?;
    let cap = limit.clamp(2, 8);
    let mut steps: Vec<SequenceStep> = pool
        .entries
        .into_iter()
        .take(cap)
        .enumerate()
        .map(|(target_pos, e)| SequenceStep {
            uid: e.uid,
            label: e.prompt,
            target_pos,
            is_due_or_weak: is_due_or_weak(e.is_due, e.familiarity),
        })
        .collect();

    if steps.len() >= 2 {
        let mut rng = if seed == 0 { 0x5EED_CAFE } else { seed };
        for i in (1..steps.len()).rev() {
            let val = next_xorshift64(&mut rng);
            let j = (val as usize) % (i + 1);
            steps.swap(i, j);
        }
        // Guarantee the initial order is not trivially solved when >= 2 steps exist.
        if steps.iter().enumerate().all(|(i, s)| s.target_pos == i) {
            steps.swap(0, 1);
        }
    }
    Ok(steps)
}

/// Load tiered `QuizCell`s (100 / 200 / 300) prioritized by `DueFirst` and grouped by stack/category.
pub fn load_quiz_grid_cells(
    session: &VaultSession,
    stack_folder: Option<&str>,
    now: UnixMs,
    limit: usize,
) -> Result<Vec<QuizCell>, ServiceError> {
    let req = MatchPairRequest {
        stack_folder: stack_folder.map(str::to_owned),
        filter: MatchFilter::DueFirst,
        now,
    };
    let pool = load_match_entries(session, &req)?;
    let rows = load_library_rows(session, now)?;
    let cap = limit.clamp(3, 9);
    let cells = pool
        .entries
        .into_iter()
        .take(cap)
        .enumerate()
        .map(|(idx, e)| {
            let category = rows
                .iter()
                .find(|r| r.uid == e.uid)
                .and_then(|r| r.row.stacks.first().cloned())
                .unwrap_or_else(|| "General".to_owned());
            let tier = match idx % 3 {
                0 => 100,
                1 => 200,
                _ => 300,
            };
            QuizCell {
                uid: e.uid,
                category,
                tier,
                prompt: e.prompt,
                answer: e.answer,
                is_due_or_weak: is_due_or_weak(e.is_due, e.familiarity),
                status: CellStatus::Open,
            }
        })
        .collect();
    Ok(cells)
}

/// Evaluate Guardrail G2 `Blitz` eligibility on the current scope (`New` vs `Learned` counts).
pub fn check_scope_blitz_eligibility(
    session: &VaultSession,
    stack_folder: Option<&str>,
    now: UnixMs,
) -> Result<BlitzEligibility, ServiceError> {
    let rows = load_library_rows(session, now)?;
    let mut new_count = 0usize;
    let mut learned_count = 0usize;
    for item in rows {
        if !in_scope(&item, stack_folder) {
            continue;
        }
        if item.row.reviews == 0 {
            new_count += 1;
        } else {
            learned_count += 1;
        }
    }
    Ok(check_blitz_eligibility(new_count, learned_count))
}
