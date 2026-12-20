//! Retries a fetch step a few times before giving up (STORY-0325). A download that fails on the network, or whose file
//! fails its SHA-256 check, is tried again; the last error is returned with the number of tries.

use std::time::Duration;

/// How many times a step is tried, and the pause before each try after the first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// Total tries, at least one.
    pub attempts: u32,
    /// The pause before the second try. Before try `n + 1` the wait is `pause * n`.
    pub pause: Duration,
}

/// Three tries; the pauses are two and then four seconds.
pub const DEFAULT_POLICY: RetryPolicy = RetryPolicy {
    attempts: 3,
    pause: Duration::from_secs(2),
};

/// Runs `op` with its try number (from 1) until it succeeds or the policy's tries are spent. `pause` is given each wait
/// (the caller injects it: [`wait`] in production, a recorder in tests). On failure returns the last error, with the
/// number of tries when there was more than one.
pub fn retry_fetch<T>(
    policy: RetryPolicy,
    mut pause: impl FnMut(Duration),
    mut op: impl FnMut(u32) -> Result<T, String>,
) -> Result<T, String> {
    let tries = policy.attempts.max(1);
    let mut last = String::new();
    for n in 1..=tries {
        match op(n) {
            Ok(value) => return Ok(value),
            Err(e) => last = e,
        }
        if n < tries {
            pause(policy.pause * n);
        }
    }
    if tries > 1 {
        Err(format!("{last} (after {tries} tries)"))
    } else {
        Err(last)
    }
}

/// Blocks the calling thread for `d`. The one place a download waits between tries.
#[allow(clippy::disallowed_methods)] // the download edge waits on purpose; domain code gets the pause injected
pub fn wait(d: Duration) {
    std::thread::sleep(d);
}
