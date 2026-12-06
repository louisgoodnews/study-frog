#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The exam pacer: spreading unseen cards over the days before an exam (STORY-0105).

mod common;

use common::forecast::{MIX, fsrs, new_card};
use studyfrog_report::exam_pacer::{exam_pace, pacer_input};
use studyfrog_srs::params::params_default;

#[test]
fn the_pacer_spreads_the_unseen_cards_over_the_days_before_the_buffer() {
    let p = params_default();
    let mut cards = vec![new_card(); 30];
    cards.push(fsrs(1.0, 95, 96)); // seen, will be forgotten by the exam without a review
    let i = pacer_input(100, 113, MIX);
    let pace = exam_pace(&cards, &i, &p).unwrap();
    assert_eq!((pace.days_left, pace.study_days), (13, 10));
    assert_eq!((pace.unseen_items, pace.volatile_items), (30, 1));
    assert_eq!(pace.required_new_per_day, 3);
    assert!(pace.on_track, "{pace:?}");
    assert!(pace.ready_share >= 0.9 && pace.reviews_per_day > 3.0 && pace.minutes_per_day > 0.0);
    assert!(exam_pace(&cards, &pacer_input(100, 100, MIX), &p).is_none());
}
