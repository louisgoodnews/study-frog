//! The retry policy: a step is tried again until it succeeds or its tries are spent (STORY-0325).

#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use std::cell::Cell;
use std::time::Duration;

use studyfrog_net::fetch_retry::{DEFAULT_POLICY, RetryPolicy, retry_fetch};

fn no_wait(_: Duration) {}

fn no_pause(attempts: u32) -> RetryPolicy {
    RetryPolicy {
        attempts,
        pause: Duration::ZERO,
    }
}

#[test]
fn a_step_that_fails_twice_then_succeeds_is_tried_three_times() {
    let calls = Cell::new(0);
    let out = retry_fetch(no_pause(3), no_wait, |n| {
        calls.set(calls.get() + 1);
        if n < 3 {
            Err(format!("fail {n}"))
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
    let out: Result<(), String> = retry_fetch(no_pause(3), no_wait, |n| {
        calls.set(calls.get() + 1);
        Err(format!("try {n} failed"))
    });
    assert_eq!(out, Err("try 3 failed (after 3 tries)".to_string()));
    assert_eq!(calls.get(), 3);
}

#[test]
fn a_single_try_policy_adds_no_count_and_zero_attempts_still_tries_once() {
    let once: Result<(), String> = retry_fetch(no_pause(1), no_wait, |_| Err("boom".to_string()));
    assert_eq!(once, Err("boom".to_string()));
    let calls = Cell::new(0);
    let zero: Result<(), String> = retry_fetch(no_pause(0), no_wait, |_| {
        calls.set(calls.get() + 1);
        Err("boom".to_string())
    });
    assert!(zero.is_err());
    assert_eq!(calls.get(), 1);
}

#[test]
fn the_default_policy_is_three_tries() {
    assert_eq!(DEFAULT_POLICY.attempts, 3);
}

#[test]
fn the_pauses_grow_with_each_retry() {
    let waits = std::cell::RefCell::new(Vec::new());
    let policy = RetryPolicy {
        attempts: 3,
        pause: Duration::from_secs(2),
    };
    let _: Result<(), String> = retry_fetch(
        policy,
        |d| waits.borrow_mut().push(d),
        |_| Err("no".to_string()),
    );
    assert_eq!(
        *waits.borrow(),
        vec![Duration::from_secs(2), Duration::from_secs(4)]
    );
}
