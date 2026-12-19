//! Screenshots asked for and not yet answered. The picture is answered by the frame that takes it; when no
//! frame does within `SHOT_WAIT`, the caller gets an error instead of waiting for ever.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::control_engine::log_failure;
use crate::control_reply::err_line;

/// How long a screenshot may wait for the frame that takes it.
pub const SHOT_WAIT: Duration = Duration::from_secs(10);

/// A screenshot request waiting for its picture.
pub struct Shot {
    /// The request's id, for the answer.
    pub id: Value,
    /// Where the answer goes.
    pub reply: Sender<String>,
    /// When the request was started.
    pub since: Instant,
    /// Set by whichever answers first: the picture or the timeout.
    pub done: Arc<AtomicBool>,
}

/// Sends `line` unless the request was already answered.
pub fn answer(done: &AtomicBool, reply: &Sender<String>, line: String) {
    if !done.swap(true, Ordering::SeqCst) {
        let _ = reply.send(line);
    }
}

/// Answers the screenshots that waited past `SHOT_WAIT` with an error, and forgets the answered ones.
pub fn expire(shots: &mut Vec<Shot>, logs: Option<&PathBuf>, wall_ms: i64) {
    shots.retain(|s| {
        if s.done.load(Ordering::SeqCst) {
            return false;
        }
        if s.since.elapsed() < SHOT_WAIT {
            return true;
        }
        let why = "the window did not draw the picture in time";
        log_failure(logs, wall_ms, why);
        answer(&s.done, &s.reply, err_line(&s.id, why));
        false
    });
}
