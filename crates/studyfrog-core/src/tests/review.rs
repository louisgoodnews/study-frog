use proptest::prelude::*;

use crate::review::{Rating, after_hint, rating_from_value, rating_value};

const ALL: [Rating; 4] = [Rating::Again, Rating::Hard, Rating::Good, Rating::Easy];

#[test]
fn value_round_trips_for_every_rating() {
    for rating in ALL {
        assert_eq!(rating_from_value(rating_value(rating)), Some(rating));
    }
}

#[test]
fn ratings_are_ordered_worst_to_best() {
    assert!(ALL.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(ALL.map(rating_value), [1, 2, 3, 4]);
}

#[test]
fn an_opened_hint_lowers_the_rating_by_one_step_and_again_stays_again() {
    assert_eq!(after_hint(Rating::Easy), Rating::Good);
    assert_eq!(after_hint(Rating::Good), Rating::Hard);
    assert_eq!(after_hint(Rating::Hard), Rating::Again);
    assert_eq!(after_hint(Rating::Again), Rating::Again);
}

proptest! {
    #[test]
    fn values_outside_one_to_four_are_rejected(v in any::<u8>()) {
        prop_assert_eq!(rating_from_value(v).is_some(), (1..=4).contains(&v));
    }
}
