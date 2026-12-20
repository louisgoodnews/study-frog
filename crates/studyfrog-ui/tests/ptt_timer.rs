#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The push-to-talk latency timer (EPIC-083): the time from release to the transcript, and the log line it writes.

use std::time::{Duration, Instant};

use studyfrog_speech::ptt_state::{Finished, PttEvent};
use studyfrog_ui::speech_choice::ptt_timer::{line, outcome, stamp_at, take_at};

#[test]
fn the_time_from_the_release_is_taken_once() {
    let base = Instant::now();
    stamp_at(base);
    assert_eq!(take_at(base + Duration::from_millis(1500)), Some(1500));
    assert_eq!(take_at(base + Duration::from_millis(2000)), None);
}

#[test]
fn the_log_line_names_the_time_and_the_outcome() {
    assert_eq!(
        line(812, "text"),
        "push-to-talk release to transcript 812 ms (text)"
    );
}

#[test]
fn each_finished_outcome_has_a_name() {
    assert_eq!(
        outcome(&PttEvent::Finished(Finished::TooShort)),
        "too short"
    );
    assert_eq!(
        outcome(&PttEvent::Finished(Finished::Failed("x".to_owned()))),
        "failed"
    );
    assert_eq!(outcome(&PttEvent::Pressed), "other");
}
