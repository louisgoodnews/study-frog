//! Random graphs keep every position finite and inside the square.

use proptest::prelude::*;
use studyfrog_graph::params::params_default;

use super::run;

proptest! {
    #[test]
    fn positions_stay_finite_and_inside_the_square(
        n in 0_usize..60,
        edges in prop::collection::vec((0_u32..60, 0_u32..60), 0..120),
        seed in any::<u64>(),
    ) {
        let p = params_default();
        let edges: Vec<_> = edges.into_iter().filter(|(a, b)| (*a as usize) < n && (*b as usize) < n).collect();
        let l = run(n, &edges, 80, seed, &p);
        for i in 0..n {
            prop_assert!(l.x[i].is_finite() && l.y[i].is_finite());
            prop_assert!(l.x[i].abs() <= l.extent && l.y[i].abs() <= l.extent);
        }
    }
}
