//! Property test: the effective priority stays in the unit interval for any inputs.

use proptest::prelude::*;
use studyfrog_srs::priority_slice::{PriorityWeights, calculate_effective_priority};

proptest! {
    #[test]
    fn effective_priority_always_in_unit_interval(
        p in -2.0..2.0f64,
        r in -2.0..2.0f64,
        f in -2.0..2.0f64,
        wp in 0.0..1.0f64,
        wr in 0.0..1.0f64,
        wf in 0.0..1.0f64,
    ) {
        let weights = PriorityWeights {
            priority_weight: wp,
            retrievability_weight: wr,
            familiarity_weight: wf,
        };
        let score = calculate_effective_priority(p, r, f, &weights);
        prop_assert!((0.0..=1.0).contains(&score));
    }
}
