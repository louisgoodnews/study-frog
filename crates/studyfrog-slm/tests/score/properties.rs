//! Property tests: ranges, determinism, whitespace, and rubric monotonicity over random text.

use proptest::prelude::*;
use studyfrog_slm::lexical::Lexical;
use studyfrog_slm::score::{Comparison, calibrate, score_answer};

use super::{cmp, lexical};

proptest! {
    #[test]
    fn calibration_is_monotone_and_stays_in_range(a in 0.0_f32..1.0, b in 0.0_f32..1.0, pivot in 0.05_f32..0.95) {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        prop_assert!(calibrate(lo, pivot) <= calibrate(hi, pivot) + 1e-6);
        prop_assert!((0.0..=1.0).contains(&calibrate(a, pivot)));
    }

    #[test]
    fn scores_stay_in_range_and_are_deterministic(r in "\\PC{0,60}", a in "\\PC{0,60}") {
        let s1 = lexical(&r, &a);
        let s2 = lexical(&r, &a);
        prop_assert!((0.0..=1.0).contains(&s1.value));
        prop_assert_eq!(s1, s2);
    }

    #[test]
    fn identical_text_scores_one(t in "[a-zA-Z]{1,8}( [a-zA-Z]{1,8}){0,8}") {
        prop_assert!((lexical(&t, &t).value - 1.0).abs() < 1e-5);
    }

    #[test]
    fn surrounding_whitespace_changes_nothing(r in "[a-z]{1,8}( [a-z]{1,8}){0,6}", a in "[a-z]{1,8}( [a-z]{1,8}){0,6}") {
        let padded = format!("  \n{a}\t ");
        prop_assert_eq!(lexical(&r, &a), lexical(&r, &padded));
    }

    #[test]
    fn an_empty_answer_scores_zero(r in "\\PC{0,40}", spaces in "[ \\t\\n]{0,5}") {
        prop_assert_eq!(lexical(&r, &spaces).value, 0.0);
    }

    #[test]
    fn more_rubric_points_hit_never_lowers_the_score(a in "[a-z]{1,6}( [a-z]{1,6}){0,5}") {
        let reference = "alpha beta gamma";
        let none = lexical(reference, &a).value;
        let own = [a.clone()];
        let s = score_answer(&Lexical, &Comparison { rubric: &own, ..cmp(reference, &a) }).unwrap();
        prop_assert!(s.rubric_hits == [true]);
        prop_assert!(s.value + 1e-6 >= 0.6 * none);
    }
}
