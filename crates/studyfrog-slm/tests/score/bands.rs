//! Verdict bands, the lexical ranking, and the calibration pivot.

use studyfrog_core::review::Rating;
use studyfrog_slm::rating::suggested_rating;
use studyfrog_slm::score::{Verdict, calibrate, verdict_for};

use super::lexical;

#[test]
fn verdict_bands_follow_the_spec_and_map_to_ratings() {
    assert_eq!(verdict_for(0.7, 0.7), Verdict::Correct);
    assert_eq!(verdict_for(0.69, 0.7), Verdict::Partial);
    assert_eq!(verdict_for(0.5, 0.7), Verdict::Partial);
    assert_eq!(verdict_for(0.49, 0.7), Verdict::Incorrect);
    assert_eq!(suggested_rating(Verdict::Correct), Rating::Good);
    assert_eq!(suggested_rating(Verdict::Partial), Rating::Hard);
    assert_eq!(suggested_rating(Verdict::Incorrect), Rating::Again);
}

#[test]
fn the_lexical_runtime_ranks_right_above_close_above_wrong() {
    let reference = "The mitochondria is the powerhouse of the cell";
    let right = lexical(reference, "mitochondria are the powerhouse of the cell").value;
    let close = lexical(reference, "the mitochondria makes energy").value;
    let wrong = lexical(reference, "the capital of France is Paris").value;
    assert!(right > close && close > wrong, "{right} {close} {wrong}");
    assert_eq!(
        lexical(reference, "the mitochondria is the powerhouse of the cell").verdict,
        Verdict::Correct
    );
    // Honest limit: word order only nudges the score; meaning is not understood.
    let swapped = lexical("dog bites man", "man bites dog").value;
    assert!(swapped < 0.95 && swapped > 0.5, "{swapped}");
}

#[test]
fn calibration_moves_the_pivot_to_point_seven_and_keeps_the_ends() {
    for pivot in [0.3_f32, 0.44, 0.7, 0.9] {
        assert_eq!(calibrate(0.0, pivot), 0.0);
        assert!((calibrate(1.0, pivot) - 1.0).abs() < 1e-6);
        assert!((calibrate(pivot, pivot) - 0.7).abs() < 1e-6);
    }
    assert!(
        (calibrate(0.4, 0.7) - 0.4).abs() < 1e-6,
        "a pivot of 0.7 changes nothing"
    );
    assert_eq!(
        calibrate(-0.2, 0.5),
        0.0,
        "negative similarity is no similarity"
    );
}
