//! The push-to-talk latency timer (EPIC-083): the time from releasing the button to the transcript, written to the
//! application log so the owner can measure it on the reference machine. The release is stamped on the UI thread;
//! the worker reads the stamp when its command has finished. No budget is set here (DEC-0101 item 2).

use std::path::Path;
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use studyfrog_service::logging::{LogEntry, LogLevel, MAX_LOG_BYTES, log_append};
use studyfrog_speech::ptt_state::{Finished, PttEvent};

/// When the button was last released, or `None` once the time has been taken.
static RELEASED: Mutex<Option<Instant>> = Mutex::new(None);

/// Stamps the moment of a release, now.
pub fn stamp_release() {
    stamp_at(Instant::now());
}

/// Stamps `at` as the moment of the last release. Split out so the timing can be tested with fixed instants.
pub fn stamp_at(at: Instant) {
    if let Ok(mut guard) = RELEASED.lock() {
        *guard = Some(at);
    }
}

/// The milliseconds from the last release to `now`, and forgets the stamp. `None` when nothing was stamped.
pub fn take_at(now: Instant) -> Option<u128> {
    let at = RELEASED.lock().ok()?.take()?;
    Some(now.saturating_duration_since(at).as_millis())
}

/// The log message for one measured answer: the milliseconds from release to the transcript, and how it ended.
pub fn line(ms: u128, outcome: &str) -> String {
    format!("push-to-talk release to transcript {ms} ms ({outcome})")
}

/// The name of how a finished command ended, as written to the log.
pub fn outcome(event: &PttEvent) -> &'static str {
    match event {
        PttEvent::Finished(Finished::Text { fallback: true, .. }) => "text, fallback model",
        PttEvent::Finished(Finished::Text { .. }) => "text",
        PttEvent::Finished(Finished::TooShort) => "too short",
        PttEvent::Finished(Finished::Failed(_)) => "failed",
        PttEvent::Finished(Finished::Speech(_)) => "speech fault",
        _ => "other",
    }
}

/// Writes the time since the last release to the application log in `logs`, with the outcome of `event`. Nothing is
/// written when no release was stamped. A log that cannot be written is ignored: logging never fails the answer.
pub fn log_finish(logs: &Path, event: &PttEvent) {
    let Some(ms) = take_at(Instant::now()) else {
        return;
    };
    let entry = LogEntry {
        at_ms: now_ms(),
        level: LogLevel::Info,
        source: "speech".to_owned(),
        message: line(ms, outcome(event)),
    };
    let _ = log_append(logs, &entry, MAX_LOG_BYTES);
}

/// The current time in Unix milliseconds, or 0 when the clock is before 1970.
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}
