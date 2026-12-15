//! A note's value is capped and its confidence rests on views.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

#[test]
fn a_note_is_capped_and_its_confidence_rests_on_views() {
    let view = |d: i64| FamEvent::View {
        at: day(d),
        active_ms: 5_000,
        expected_ms: Some(1_000_000),
    };
    let many: Vec<FamEvent> = (0..400).map(|d| view(d / 200 + d)).collect();
    let note = FamContext {
        is_note: true,
        ..plain()
    };
    let got = familiarity(&many, day(500), &note, &fam_params_default()).unwrap();
    assert!(got.value <= 0.8 + f32::EPSILON);
    assert!(
        (got.confidence - 0.5).abs() < f32::EPSILON,
        "a note never gets more than half"
    );
    let card = familiarity(&ten_reviews(), day(260), &plain(), &fam_params_default()).unwrap();
    assert_eq!(card.confidence, 1.0);
    let one = familiarity(
        &[rating(0, Good, 1.0)],
        day(0),
        &plain(),
        &fam_params_default(),
    )
    .unwrap();
    assert!((one.confidence - 0.2).abs() < f32::EPSILON);
}
