#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The familiarity penalty of an opened hint (DEC-0091): a hinted rating ends below an unaided one with the same
//! saved rating, and an unhinted history folds as before.

use studyfrog_core::review::Rating;
use studyfrog_core::time::UnixMs;
use studyfrog_report::familiarity::{FamContext, FamEvent, fam_params_default, familiarity};

const T0: i64 = 1_700_000_000_000;

fn rating(rating: Rating) -> FamEvent {
    FamEvent::Rating {
        at: UnixMs(T0),
        rating,
        answer_ms: None,
        expected_ms: None,
    }
}

fn value(events: &[FamEvent]) -> f32 {
    familiarity(
        events,
        UnixMs(T0),
        &FamContext::default(),
        &fam_params_default(),
    )
    .expect("a history gives a value")
    .value
}

#[test]
fn an_unhinted_history_folds_as_before() {
    // One Good rating from zero: gain_good (0.30) times the full gap, nothing else.
    let v = value(&[rating(Rating::Good)]);
    assert!((v - 0.30).abs() < 1e-4, "got {v}");
}

#[test]
fn a_hint_takes_off_the_loss_share_after_its_rating() {
    let hinted = value(&[rating(Rating::Good), FamEvent::Hint { at: UnixMs(T0) }]);
    let expected = 0.30 * (1.0 - fam_params_default().loss_hint);
    assert!((hinted - expected).abs() < 1e-4, "got {hinted}");
}

#[test]
fn a_hinted_item_ends_below_an_unaided_one_with_the_same_saved_rating() {
    // A Good a second earlier gives the item some familiarity for the Hard rating to take away from.
    let earlier = FamEvent::Rating {
        at: UnixMs(T0 - 1_000),
        rating: Rating::Good,
        answer_ms: None,
        expected_ms: None,
    };
    let unaided = value(&[earlier, rating(Rating::Hard)]);
    let hinted = value(&[
        earlier,
        rating(Rating::Hard),
        FamEvent::Hint { at: UnixMs(T0) },
    ]);
    assert!(
        hinted < unaided,
        "hinted {hinted} not below unaided {unaided}"
    );
}
