#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Properties of reading suggestions, and the storage round trip of a difficulty mark.

use proptest::prelude::*;
use studyfrog_core::event::{
    Difficulty, EventKind, event_from_parts, event_name, event_payload, is_item_event,
};
use studyfrog_core::review::Rating;
use studyfrog_rehearsal::reading::{Reason, reading_params_default, suggest};

proptest! {
    #[test]
    fn a_suggestion_never_repeats_or_softens_the_given_rating(
        words in 0_usize..200, ms in 0_u32..30_000, prev in prop::option::of(1_u8..5), rated in 1_u8..5,
    ) {
        let to = |v: u8| studyfrog_core::review::rating_from_value(v).unwrap();
        let p = reading_params_default();
        let (previous, rated) = (prev.map(to), to(rated));
        if let Some(s) = suggest(words, ms, previous, rated, &p) {
            prop_assert!(s.rating != rated);
            prop_assert!(words >= p.min_words);
            prop_assert!(rated >= Rating::Good, "a low rating is never overridden");
            match s.reason {
                Reason::Slow => prop_assert!(s.rating < rated, "slow means harder"),
                Reason::KnownAndFast => prop_assert!(s.rating == Rating::Easy && previous.is_some()),
                Reason::NewAndFast => prop_assert!(s.rating == Rating::Hard && previous.is_none()),
                Reason::MarkedDifficult | Reason::MarkedEasy => prop_assert!(false, "only suggest() is tested here"),
            }
        }
    }
}

#[test]
fn a_mark_survives_being_stored_and_loaded() {
    for d in [Difficulty::Easy, Difficulty::Medium, Difficulty::Difficult] {
        let kind = EventKind::ItemMarked(d);
        assert!(is_item_event(&kind));
        let back = event_from_parts(event_name(&kind), event_payload(&kind).as_deref());
        assert_eq!(back, Some(kind));
    }
    assert_eq!(event_from_parts("item_marked", Some("tough")), None);
    assert_eq!(event_from_parts("item_marked", None), None);
}
