//! Property tests: debrief invariants hold for arbitrary tile sequences.

use proptest::prelude::*;
use studyfrog_rehearsal::match_debrief::{
    DebriefPairInfo, build_debrief, new_attempt_log, step_with_log,
};
use studyfrog_rehearsal::match_mode::match_session_new;

use super::sample_pairs;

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
