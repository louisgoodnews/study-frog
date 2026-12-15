//! Property tests of the forecast: never negative, always the requested length.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

proptest! {
    #[test]
    fn forecasts_are_never_negative_and_have_the_requested_length(
        due in prop::collection::vec((-20_i64..40, 1.0_f32..200.0), 0..40),
        growth in 1.0_f32..4.0, lapse in 0.0_f32..0.5, new in 0.0_f32..30.0, days in 1_usize..60,
    ) {
        let items: Vec<ScheduledItem> = due.iter().map(|(d, i)| ScheduledItem { due_day: *d, interval_days: *i }).collect();
        let m = Model { growth, first_interval_days: 2.0, lapse_rate: lapse, new_per_day: new };
        let f = forecast(&items, &m, 0, days);
        prop_assert_eq!(f.len(), days);
        prop_assert!(f.iter().all(|x| *x >= 0.0 && x.is_finite()));
        let again = forecast(&items, &m, 0, days);
        prop_assert_eq!(f, again);
    }
}
