#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Property tests: every spaced review is counted once in each survival breakdown (STORY-0107).

use proptest::prelude::*;
use studyfrog_report::retention_survival::{SurvivalReview, survival_report};
use studyfrog_srs::params::params_default;

fn rv(item: u64, rating: studyfrog_core::review::Rating, elapsed_days: f32) -> SurvivalReview {
    SurvivalReview {
        item,
        rating,
        elapsed_days,
    }
}

proptest! {
    #[test]
    fn every_spaced_review_is_counted_once_in_each_breakdown(
        steps in proptest::collection::vec((0_u64..5, 1_u8..=4, 0.0_f32..60.0), 0..80)
    ) {
        let mut seen = std::collections::HashSet::new();
        let mut spaced = 0;
        let reviews: Vec<SurvivalReview> = steps.iter().map(|(item, rating, gap)| {
            let first = seen.insert(*item);
            let gap = if first { 0.0 } else { *gap };
            spaced += u32::from(!first && gap >= 1.0);
            rv(*item, studyfrog_core::review::rating_from_value(*rating).unwrap(), gap)
        }).collect();
        let r = survival_report(&reviews, &params_default());
        prop_assert_eq!(r.young.reviews + r.mature.reviews, spaced);
        prop_assert_eq!(r.early.reviews + r.on_time.reviews + r.overdue.reviews, spaced);
        prop_assert_eq!(r.tiers.iter().map(|t| t.total.reviews).sum::<u32>(), spaced);
        let binned: u32 = r.tiers.iter().flat_map(|t| t.bins.iter()).map(|b| b.count.reviews).sum();
        prop_assert_eq!(binned, spaced);
        prop_assert!(r.true_retention.reviews <= r.mature.reviews);
    }
}
