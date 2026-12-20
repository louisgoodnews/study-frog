//! The retry policy: which failures are tried again, how long the pauses are, and the final message (STORY-0325, DEC-0118).

#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use std::cell::Cell;
use std::time::Duration;

use studyfrog_net::fetch_retry::{
    DEFAULT_POLICY, FetchFailure, RetryPolicy, is_retryable, pause_after, retry_fetch,
};

fn no_wait(_: Duration) {}

fn no_pause(attempts: u32) -> RetryPolicy {
    RetryPolicy {
        attempts,
        pause: Duration::ZERO,
        cap: Duration::ZERO,
    }
}

#[test]
fn a_network_failure_twice_then_success_is_tried_three_times() {
    let calls = Cell::new(0);
    let out = retry_fetch(no_pause(5), no_wait, is_retryable, |n| {
        calls.set(calls.get() + 1);
        if n < 3 {
            Err(FetchFailure::Network(format!("fail {n}")))
        } else {
            Ok(n)
        }
    });
    assert_eq!(out, Ok(3));
    assert_eq!(calls.get(), 3);
}

#[test]
fn exhausted_tries_return_the_last_error_with_the_count() {
    let calls = Cell::new(0);
    let out: Result<(), String> = retry_fetch(no_pause(3), no_wait, is_retryable, |n| {
        calls.set(calls.get() + 1);
        Err(FetchFailure::Network(format!("try {n} failed")))
    });
    assert_eq!(out, Err("try 3 failed (after 3 tries)".to_string()));
    assert_eq!(calls.get(), 3);
}

#[test]
fn a_404_is_never_retried() {
    let calls = Cell::new(0);
    let out: Result<(), String> = retry_fetch(DEFAULT_POLICY, no_wait, is_retryable, |_| {
        calls.set(calls.get() + 1);
        Err(FetchFailure::Status(404))
    });
    assert_eq!(out, Err("unexpected HTTP 404".to_string()));
    assert_eq!(calls.get(), 1);
}

#[test]
fn transient_statuses_are_retried_and_local_errors_are_not() {
    for code in [408, 429, 500, 503, 599] {
        assert!(is_retryable(&FetchFailure::Status(code), 1), "{code}");
    }
    for code in [400, 401, 403, 404, 410] {
        assert!(!is_retryable(&FetchFailure::Status(code), 1), "{code}");
    }
    assert!(!is_retryable(&FetchFailure::Local("disk full".into()), 1));
}

#[test]
fn a_digest_mismatch_is_retried_once_only() {
    let calls = Cell::new(0);
    let out: Result<(), String> = retry_fetch(DEFAULT_POLICY, no_wait, is_retryable, |_| {
        calls.set(calls.get() + 1);
        Err(FetchFailure::Digest("checksum mismatch".into()))
    });
    assert_eq!(out, Err("checksum mismatch (after 2 tries)".to_string()));
    assert_eq!(calls.get(), 2);
}

#[test]
fn a_single_try_policy_adds_no_count_and_zero_attempts_still_tries_once() {
    let once: Result<(), String> = retry_fetch(no_pause(1), no_wait, is_retryable, |_| {
        Err(FetchFailure::Network("boom".into()))
    });
    assert_eq!(once, Err("boom".to_string()));
    let calls = Cell::new(0);
    let zero: Result<(), String> = retry_fetch(no_pause(0), no_wait, is_retryable, |_| {
        calls.set(calls.get() + 1);
        Err(FetchFailure::Network("boom".into()))
    });
    assert!(zero.is_err());
    assert_eq!(calls.get(), 1);
}

#[test]
fn the_default_policy_is_five_tries_with_a_sixty_second_cap() {
    assert_eq!(DEFAULT_POLICY.attempts, 5);
    assert_eq!(DEFAULT_POLICY.pause, Duration::from_secs(5));
    assert_eq!(DEFAULT_POLICY.cap, Duration::from_secs(60));
}

#[test]
fn the_pauses_double_and_stop_at_the_cap() {
    let waits = std::cell::RefCell::new(Vec::new());
    let _: Result<(), String> = retry_fetch(
        DEFAULT_POLICY,
        |d| waits.borrow_mut().push(d),
        is_retryable,
        |_| Err(FetchFailure::Network("no".into())),
    );
    let secs: Vec<u64> = waits.borrow().iter().map(Duration::as_secs).collect();
    assert_eq!(secs, vec![5, 10, 20, 40]);
    let capped = RetryPolicy {
        attempts: 9,
        pause: Duration::from_secs(5),
        cap: Duration::from_secs(60),
    };
    assert_eq!(pause_after(capped, 6), Duration::from_secs(60));
}
