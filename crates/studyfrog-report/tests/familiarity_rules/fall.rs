//! The fall pauses for a finished item and after the exam; no history has no value; an edit changes nothing.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

#[test]
fn the_fall_pauses_for_a_finished_item_and_after_the_exam() {
    let events = [rating(0, Easy, 1.0)];
    let free = value(&events, 365, &plain());
    assert!((free - 0.225).abs() < 0.001, "half after a year");
    assert!(
        (value(
            &events,
            365,
            &FamContext {
                done: true,
                ..plain()
            }
        ) - 0.45)
            .abs()
            < 0.001
    );
    let exam_at = |d: i64| FamContext {
        exam: Some(day(d)),
        ..plain()
    };
    assert!(
        (value(&events, 365, &exam_at(0)) - 0.45).abs() < 0.001,
        "the exam was the day of the last contact"
    );
    assert!(
        (value(&events, 365, &exam_at(365)) - free).abs() < 0.001,
        "an exam today still lets it fall"
    );
    assert!(
        (value(&events, 365, &exam_at(10_000)) - free).abs() < 0.001,
        "an exam in the future changes nothing"
    );
    let half = value(&events, 365, &exam_at(182));
    assert!(
        half > free && half < 0.45,
        "it falls only until the exam: {half}"
    );
}

#[test]
fn no_history_has_no_value_and_an_edit_changes_nothing_under_an_exponential_fall() {
    assert!(familiarity(&[], day(0), &plain(), &fam_params_default()).is_none());
    let base = [rating(0, Good, 1.0)];
    let mut edited = base.to_vec();
    edited.push(FamEvent::Edit { at: day(300) });
    let (a, b) = (value(&base, 365, &plain()), value(&edited, 365, &plain()));
    assert!(
        (a - b).abs() < 1e-5,
        "an edit is kept as an event but neither raises nor resets anything: {a} {b}"
    );
}
