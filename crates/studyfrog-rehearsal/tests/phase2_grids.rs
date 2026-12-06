#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Phase 2 serious-game state machines: sequence and quiz grid tests.

use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::quiz_grid::{
    CellStatus, QuizCell, answer_cell, is_grid_complete, new_quiz_grid, pick_cell,
    quiz_grid_debrief, reveal_cell,
};
use studyfrog_rehearsal::sequence::{
    SequenceStep, new_sequence_session, sequence_debrief, submit_sequence, swap_sequence,
};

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
