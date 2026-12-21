//! Retries a fetch step before giving up (STORY-0325, DEC-0118). Only a failure that may pass on a second try is retried:
//! a network error, HTTP 408, 429 or 5xx, and a digest mismatch (once). A 404 or a local disk error is final.

use std::fmt;
use std::time::Duration;

/// How many times a step is tried, and how the pause before each retry grows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// Total tries, at least one.
    pub attempts: u32,
    /// The pause before the second try; each later pause doubles it.
    pub pause: Duration,
    /// The longest single pause.
    pub cap: Duration,
}

/// Five tries; the pauses are 5, 10, 20 and 40 seconds, never more than 60.
pub const DEFAULT_POLICY: RetryPolicy = RetryPolicy {
    attempts: 5,
    pause: Duration::from_secs(5),
    cap: Duration::from_secs(60),
};

/// The pause after try `n` (from 1): `pause` doubled for each earlier retry, never more than `cap`.
pub fn pause_after(policy: RetryPolicy, n: u32) -> Duration {
    let factor = 1u32.checked_shl(n.saturating_sub(1)).unwrap_or(u32::MAX);
    policy.pause.saturating_mul(factor).min(policy.cap)
}

/// Why one download try failed. Only the kind decides whether a retry can help.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchFailure {
    /// The connection failed, timed out, or dropped mid-body.
    Network(String),
    /// The server answered with this HTTP status.
    Status(u16),
    /// The file's SHA-256 did not match; the partial file is removed.
    Digest(String),
    /// A local problem (disk, rename, checksum read); a retry cannot fix it.
    Local(String),
}

impl fmt::Display for FetchFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Network(m) | Self::Digest(m) | Self::Local(m) => f.write_str(m),
            Self::Status(code) => write!(f, "unexpected HTTP {code}"),
        }
    }
}

/// Whether a failed try `try_no` (from 1) is worth another try. A digest mismatch gets one retry only, because each
/// retry downloads the whole file again.
pub fn is_retryable(err: &FetchFailure, try_no: u32) -> bool {
    match err {
        FetchFailure::Network(_) => true,
        FetchFailure::Status(code) => matches!(code, 408 | 429 | 500..=599),
        FetchFailure::Digest(_) => try_no < 2,
        FetchFailure::Local(_) => false,
    }
}

/// Runs `op` with its try number (from 1) until it succeeds, the policy's tries are spent, or `retryable` says the
/// failure cannot pass. `pause` is given each wait (the caller injects it: [`wait`] in production, a recorder in tests).
/// On failure returns the last error, with the number of tries when there was more than one.
pub fn retry_fetch<T, E: fmt::Display>(
    policy: RetryPolicy,
    mut pause: impl FnMut(Duration),
    retryable: impl Fn(&E, u32) -> bool,
    mut op: impl FnMut(u32) -> Result<T, E>,
) -> Result<T, String> {
    let tries = policy.attempts.max(1);
    let mut n = 1;
    loop {
        let err = match op(n) {
            Ok(value) => return Ok(value),
            Err(e) => e,
        };
        if n >= tries || !retryable(&err, n) {
            return Err(if n > 1 {
                format!("{err} (after {n} tries)")
            } else {
                err.to_string()
            });
        }
        pause(pause_after(policy, n));
        n += 1;
    }
}

/// Blocks the calling thread for `d`. The one place a download waits between tries.
#[allow(clippy::disallowed_methods)] // the download edge waits on purpose; domain code gets the pause injected
pub fn wait(d: Duration) {
    std::thread::sleep(d);
}
