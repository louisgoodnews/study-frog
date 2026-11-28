#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Phase 2 serious-game and Initial Learning domain state-machine tests.

use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::blitz_gate::{BlitzEligibility, check_blitz_eligibility};
use studyfrog_rehearsal::encode_gate::{
    EncodeItem, EncodePhase, ScaffoldKind, current_encode_item, new_encode_gate, proceed_to_gate,
    reveal_scaffold, skip_encode_phase, submit_gate_result,
};
use studyfrog_rehearsal::quiz_grid::{
    CellStatus, QuizCell, answer_cell, is_grid_complete, new_quiz_grid, pick_cell,
    quiz_grid_debrief, reveal_cell,
};
use studyfrog_rehearsal::sequence::{
    SequenceStep, new_sequence_session, sequence_debrief, submit_sequence, swap_sequence,
};
use studyfrog_rehearsal::survival::{
    SurvivalItem, SurvivalOutcome, current_survival_item, new_survival_session, rate_survival,
    reveal_survival, survival_debrief,
};

#[test]
fn encode_gate_transitions_and_allows_learner_skip() {
    let items = vec![
        EncodeItem {
            uid: Uid(1),
            title: "Cell".into(),
            prompt: "What is ATP?".into(),
            answer: "Energy currency of the cell".into(),
            hint: "Energy currency...".into(),
            scaffold: ScaffoldKind::WorkedCue,
            is_new: true,
        },
        EncodeItem {
            uid: Uid(2),
            title: "DNA".into(),
            prompt: "Why double helix?".into(),
            answer: "Base-pair hydrogen bonding".into(),
            hint: "Explain why...".into(),
            scaffold: ScaffoldKind::ElaborativePrompt,
            is_new: true,
        },
    ];
    let s = new_encode_gate(items);
    assert_eq!(s.phase, EncodePhase::Scaffold);
    assert_eq!(current_encode_item(&s).unwrap().uid, Uid(1));

    let s = reveal_scaffold(&s);
    assert!(s.revealed);
    let s = proceed_to_gate(&s);
    assert_eq!(s.phase, EncodePhase::RetrievalGate);
    assert!(!s.revealed);

    let s = submit_gate_result(&s, false);
    assert_eq!(s.phase, EncodePhase::Scaffold);
    assert_eq!(s.missed_uids, vec![Uid(1)]);

    let skipped = skip_encode_phase(&s);
    assert_eq!(skipped.phase, EncodePhase::Skipped);
    assert!(current_encode_item(&skipped).is_none());

    let s = proceed_to_gate(&s);
    let s = submit_gate_result(&s, true);
    assert_eq!(s.phase, EncodePhase::Passed);
    assert_eq!(s.recalled_count, 1);
    assert_eq!(s.missed_uids, vec![Uid(1)]);
}

#[test]
fn blitz_gate_refuses_when_fewer_than_two_learned_items() {
    assert!(matches!(
        check_blitz_eligibility(5, 1),
        BlitzEligibility::Refused { .. }
    ));
    assert_eq!(
        check_blitz_eligibility(3, 4),
        BlitzEligibility::Allowed {
            learned_count: 4,
            excluded_new_count: 3
        }
    );
}

#[test]
fn survival_tracks_hearts_streaks_and_debrief() {
    let items: Vec<_> = (1..=4)
        .map(|n| SurvivalItem {
            uid: Uid(n),
            title: format!("Item {n}"),
            prompt: format!("Q{n}"),
            answer: format!("A{n}"),
            is_due_or_weak: n <= 3,
        })
        .collect();
    let s = new_survival_session(items);
    assert_eq!(s.hearts, 3);
    assert_eq!(current_survival_item(&s).unwrap().uid, Uid(1));

    let s = reveal_survival(&s);
    assert!(s.revealed);
    let s = rate_survival(&s, true);
    let s = rate_survival(&s, false);
    let s = rate_survival(&s, false);
    let s = rate_survival(&s, false);
    assert_eq!(s.outcome, SurvivalOutcome::OutOfHearts);
    let debrief = survival_debrief(&s);
    assert_eq!(debrief.best_streak, 1);
    assert_eq!(debrief.accuracy_pct, 25);
    assert_eq!(debrief.due_or_weak_count, 3);
    assert_eq!(debrief.missed_uids, vec![Uid(2), Uid(3), Uid(4)]);
}

#[test]
fn sequence_swaps_and_grades_exact_positions() {
    let steps = vec![
        SequenceStep {
            uid: Uid(10),
            label: "Step 2".into(),
            target_pos: 1,
            is_due_or_weak: true,
        },
        SequenceStep {
            uid: Uid(11),
            label: "Step 1".into(),
            target_pos: 0,
            is_due_or_weak: false,
        },
    ];
    let s = new_sequence_session(steps);
    let s = swap_sequence(&s, 0, 1);
    assert_eq!(s.moves, 1);
    let s = submit_sequence(&s);
    let d = sequence_debrief(&s);
    assert_eq!(d.exact_matches, 2);
    assert_eq!(d.accuracy_pct, 100);
    assert!(d.missed_uids.is_empty());
}

#[test]
fn quiz_grid_awards_tier_points_and_collects_missed_uids() {
    let cells = vec![
        QuizCell {
            uid: Uid(20),
            category: "Bio".into(),
            tier: 100,
            prompt: "Q1".into(),
            answer: "A1".into(),
            is_due_or_weak: true,
            status: CellStatus::Open,
        },
        QuizCell {
            uid: Uid(21),
            category: "Bio".into(),
            tier: 200,
            prompt: "Q2".into(),
            answer: "A2".into(),
            is_due_or_weak: false,
            status: CellStatus::Open,
        },
    ];
    let s = new_quiz_grid(cells);
    let s = pick_cell(&s, 0);
    let s = reveal_cell(&s);
    assert!(s.revealed);
    let s = answer_cell(&s, true);
    let s = pick_cell(&s, 1);
    let s = answer_cell(&s, false);
    assert!(is_grid_complete(&s));
    let d = quiz_grid_debrief(&s);
    assert_eq!(d.points, 100);
    assert_eq!(d.won, 1);
    assert_eq!(d.missed, 1);
    assert_eq!(d.missed_uids, vec![Uid(21)]);
}
