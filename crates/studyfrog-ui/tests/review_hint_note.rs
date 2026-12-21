#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The review's note on a changed rating after a hint (STORY-0326 criterion 8, DEC-0098).

mod common;

use common::runs::{finished_hinted_run, finished_run};
use common::views::harness;
use egui_kittest::kittest::Queryable;
use studyfrog_core::review::Rating;

const NOTE: &str = "The rating was saved as you chose. A hint lowers the rating only for the rating pressed during rehearsal.";

#[test]
fn an_item_whose_hint_was_opened_says_the_changed_rating_is_saved_as_chosen() {
    let m = finished_hinted_run(12.0, Some(Rating::Good), Rating::Good);
    let mut h = harness(m);
    h.run();
    assert!(h.query_by_label(NOTE).is_some());
    assert!(
        h.query_by_label("Change the rating of Numbers to Hard")
            .is_some()
    );
}

#[test]
fn an_item_without_a_hint_shows_no_such_note() {
    let m = finished_run(12.0, Some(Rating::Good), Rating::Good);
    let mut h = harness(m);
    h.run();
    assert!(h.query_by_label(NOTE).is_none());
    assert!(
        h.query_by_label("Change the rating of Numbers to Hard")
            .is_some()
    );
}
