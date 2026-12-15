#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Unit and property tests for Match Mode stealth attempt logging and debriefing.

use studyfrog_rehearsal::match_debrief::{
    ConfusionSummary, DebriefPairInfo, build_debrief, new_attempt_log, step_with_log,
};
use studyfrog_rehearsal::match_mode::{MatchOutcome, TileKind, match_session_new};

#[path = "match_debrief/edge_cases.rs"]
mod edge_cases;
#[path = "match_debrief/invariants.rs"]
mod invariants;

fn sample_pairs(n: usize) -> Vec<(String, String)> {
    (0..n)
        .map(|i| (format!("Prompt {i}"), format!("Answer {i}")))
        .collect()
}

fn pair_tile(
    session: &studyfrog_rehearsal::match_mode::MatchModeSession,
    pair_id: usize,
    kind: TileKind,
) -> usize {
    session
        .tiles
        .iter()
        .position(|t| t.pair_id == pair_id && t.kind == kind)
        .unwrap()
}

#[test]
fn clean_round_produces_100_percent_first_try_accuracy_and_no_confusions() {
    let pairs = sample_pairs(3);
    let mut session = match_session_new(&pairs, 100, 42);
    let mut log = new_attempt_log();
    let meta: Vec<DebriefPairInfo> = (0..3)
        .map(|i| DebriefPairInfo {
            pair_id: i,
            prompt: format!("Prompt {i}"),
            answer: format!("Answer {i}"),
            is_due: i == 0,
            familiarity: Some(0.8),
        })
        .collect();

    for pid in 0..3 {
        let p = pair_tile(&session, pid, TileKind::Prompt);
        let a = pair_tile(&session, pid, TileKind::Answer);
        step_with_log(&mut session, &mut log, p, 200);
        step_with_log(&mut session, &mut log, a, 300);
    }

    assert!(session.completed);
    let debrief = build_debrief(&session, &log, &meta);
    assert_eq!(debrief.total_pairs, 3);
    assert_eq!(debrief.clean_count, 3);
    assert!(debrief.missed_pair_ids.is_empty());
    assert_eq!(debrief.first_try_accuracy_pct, 100.0);
    assert_eq!(debrief.attempt_accuracy_pct, 100.0);
    assert_eq!(debrief.due_or_weak_count, 1);
    assert!(!debrief.mastered_only_round);
    assert!(debrief.confusions.is_empty());
}

#[test]
fn mismatches_log_normalized_confusions_and_prioritize_most_confused_pairs() {
    let pairs = sample_pairs(3);
    let mut session = match_session_new(&pairs, 0, 7);
    let mut log = new_attempt_log();

    let p0 = pair_tile(&session, 0, TileKind::Prompt);
    let a0 = pair_tile(&session, 0, TileKind::Answer);
    let p1 = pair_tile(&session, 1, TileKind::Prompt);
    let a1 = pair_tile(&session, 1, TileKind::Answer);
    let p2 = pair_tile(&session, 2, TileKind::Prompt);
    let a2 = pair_tile(&session, 2, TileKind::Answer);

    // Mismatch (2, 0) twice and (1, 0) once.
    step_with_log(&mut session, &mut log, p2, 100);
    let out = step_with_log(&mut session, &mut log, a0, 200);
    assert!(matches!(out, MatchOutcome::Mismatch { .. }));

    step_with_log(&mut session, &mut log, p0, 1_300);
    step_with_log(&mut session, &mut log, a2, 1_400);

    step_with_log(&mut session, &mut log, p1, 2_500);
    step_with_log(&mut session, &mut log, a0, 2_600);

    // Now match all 3 pairs.
    for (p, a) in [(p0, a0), (p1, a1), (p2, a2)] {
        step_with_log(&mut session, &mut log, p, 3_700);
        step_with_log(&mut session, &mut log, a, 3_800);
    }

    let debrief = build_debrief(&session, &log, &[]);
    assert_eq!(debrief.clean_count, 0);
    assert_eq!(
        debrief.confusions,
        vec![
            ConfusionSummary {
                pair_a: 0,
                pair_b: 2,
                count: 2
            },
            ConfusionSummary {
                pair_a: 0,
                pair_b: 1,
                count: 1
            },
        ]
    );
    assert_eq!(debrief.missed_pair_ids, vec![0, 2, 1]);
    assert_eq!(debrief.first_try_accuracy_pct, 0.0);
    assert!((debrief.attempt_accuracy_pct - 50.0).abs() < 0.01);
}
