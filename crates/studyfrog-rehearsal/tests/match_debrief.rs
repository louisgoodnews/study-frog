#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Unit and property tests for Match Mode stealth attempt logging and debriefing.

use proptest::prelude::*;
use studyfrog_rehearsal::match_debrief::{
    ConfusionSummary, DebriefPairInfo, build_debrief, is_due_or_weak, mastery_nudge,
    new_attempt_log, step_with_log,
};
use studyfrog_rehearsal::match_mode::{MatchOutcome, TileKind, match_session_new};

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

#[test]
fn empty_session_and_zero_attempts_never_produce_nan() {
    let empty_session = match_session_new(&[], 0, 0);
    let log = new_attempt_log();
    let debrief = build_debrief(&empty_session, &log, &[]);
    assert!(!debrief.first_try_accuracy_pct.is_nan());
    assert!(!debrief.attempt_accuracy_pct.is_nan());
    assert_eq!(debrief.first_try_accuracy_pct, 0.0);
    assert_eq!(debrief.attempt_accuracy_pct, 0.0);

    let active = match_session_new(&sample_pairs(2), 0, 1);
    let zero_log = new_attempt_log();
    let d2 = build_debrief(&active, &zero_log, &[]);
    assert!(!d2.first_try_accuracy_pct.is_nan());
    assert!(!d2.attempt_accuracy_pct.is_nan());
    assert_eq!(d2.attempt_accuracy_pct, 0.0);
}

#[test]
fn is_due_or_weak_and_mastery_nudge_cover_anti_farming_and_remediation() {
    assert!(is_due_or_weak(true, Some(0.95)));
    assert!(is_due_or_weak(false, None));
    assert!(is_due_or_weak(false, Some(0.49)));
    assert!(!is_due_or_weak(false, Some(0.5)));
    assert!(!is_due_or_weak(false, Some(0.9)));

    let pairs = sample_pairs(2);
    let mut session = match_session_new(&pairs, 0, 9);
    let mut log = new_attempt_log();
    for pid in 0..2 {
        let p = pair_tile(&session, pid, TileKind::Prompt);
        let a = pair_tile(&session, pid, TileKind::Answer);
        step_with_log(&mut session, &mut log, p, 100);
        step_with_log(&mut session, &mut log, a, 200);
    }
    let mastered_meta: Vec<DebriefPairInfo> = (0..2)
        .map(|i| DebriefPairInfo {
            pair_id: i,
            prompt: format!("Prompt {i}"),
            answer: format!("Answer {i}"),
            is_due: false,
            familiarity: Some(0.85),
        })
        .collect();
    let mastered_debrief = build_debrief(&session, &log, &mastered_meta);
    assert!(mastered_debrief.mastered_only_round);
    let nudge = mastery_nudge(&mastered_debrief, true).unwrap();
    assert!(nudge.contains("Due first"));
    assert!(mastery_nudge(&mastered_debrief, false).is_none());
}

proptest! {
    #[test]
    fn debrief_invariants_hold_for_arbitrary_tile_sequences(
        pair_count in 2usize..=8,
        seed in any::<u64>(),
        steps in prop::collection::vec((0usize..16, 1u32..500), 1..80),
    ) {
        let pairs = sample_pairs(pair_count);
        let mut session = match_session_new(&pairs, 0, seed);
        let mut log = new_attempt_log();
        let meta: Vec<DebriefPairInfo> = (0..pair_count)
            .map(|i| DebriefPairInfo {
                pair_id: i,
                prompt: format!("Prompt {i}"),
                answer: format!("Answer {i}"),
                is_due: i % 2 == 0,
                familiarity: Some(if i % 2 == 0 { 0.3 } else { 0.8 }),
            })
            .collect();

        let mut t = 0u32;
        for (raw_idx, dt) in steps {
            t = t.saturating_add(dt);
            let idx = raw_idx % session.tiles.len();
            step_with_log(&mut session, &mut log, idx, t);
        }

        let debrief = build_debrief(&session, &log, &meta);
        prop_assert_eq!(debrief.total_pairs, pair_count);
        prop_assert!(!debrief.first_try_accuracy_pct.is_nan());
        prop_assert!(!debrief.attempt_accuracy_pct.is_nan());
        prop_assert!((0.0..=100.0).contains(&debrief.first_try_accuracy_pct));
        prop_assert!((0.0..=100.0).contains(&debrief.attempt_accuracy_pct));
        prop_assert!(debrief.clean_count <= debrief.total_pairs);
        prop_assert!(debrief.clean_count + debrief.missed_pair_ids.len() <= debrief.total_pairs);
        if session.completed {
            prop_assert_eq!(debrief.clean_count + debrief.missed_pair_ids.len(), debrief.total_pairs);
        }
        for c in &debrief.confusions {
            prop_assert!(c.pair_a < c.pair_b);
            prop_assert!(c.count >= 1);
        }
        for win in debrief.confusions.windows(2) {
            let (a, b) = (win[0], win[1]);
            prop_assert!(a.count > b.count || (a.count == b.count && (a.pair_a, a.pair_b) < (b.pair_a, b.pair_b)));
        }
    }
}
