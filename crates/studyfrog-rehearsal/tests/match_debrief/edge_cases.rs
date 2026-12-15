//! Empty rounds, zero attempts, the due-or-weak rule, and the mastery nudge.

use studyfrog_rehearsal::match_debrief::{
    DebriefPairInfo, build_debrief, is_due_or_weak, mastery_nudge, new_attempt_log, step_with_log,
};
use studyfrog_rehearsal::match_mode::{TileKind, match_session_new};

use super::{pair_tile, sample_pairs};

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
