#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Property tests for the simulated forecast band (STORY-0105).

use proptest::prelude::*;
use studyfrog_report::forecast_sim::simulate_forecast;
use studyfrog_report::sim_engine::{SimCard, SimSetup};
use studyfrog_srs::params::params_default;

mod common;

use common::forecast::{fsrs, setup};

proptest! {
    #[test]
    fn the_band_is_ordered_and_never_negative(
        cards in proptest::collection::vec((0.5_f32..200.0, 0_i64..60, 0_i64..20), 0..40),
        miss in 0.0_f32..0.5,
    ) {
        let p = params_default();
        let deck: Vec<SimCard> = cards.iter().map(|(s, ago, due)| fsrs(*s, 100 - ago, 100 + due)).collect();
        let s = SimSetup { miss_probability: miss, ..setup(20, 5) };
        for d in simulate_forecast(&deck, &s, &p) {
            prop_assert!(d.p10 <= d.p50 && d.p50 <= d.p90);
            prop_assert!(d.new >= 0.0 && d.young >= 0.0 && d.minutes >= 0.0);
            prop_assert!(d.minutes_p10 <= d.minutes_p90);
        }
    }
}
