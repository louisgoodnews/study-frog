//! The most recent log lines, kept in memory so a crash report can show what the program was doing.

use std::collections::VecDeque;
use std::fmt::Debug;
use std::sync::Mutex;

use tracing::field::{Field, Visit};
use tracing::{Event, Subscriber};
use tracing_subscriber::layer::{Context, Layer};

/// How many lines are kept. The oldest go first.
pub const RECENT_LINES: usize = 200;

/// The buffer behind [`recent_lines`] and [`remember`].
static RECENT: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

/// Returns the kept lines, oldest first. A poisoned buffer reads as empty.
#[must_use]
pub fn recent_lines() -> Vec<String> {
    RECENT
        .lock()
        .map(|lines| lines.iter().cloned().collect())
        .unwrap_or_default()
}

/// Keeps `line` as the newest, dropping the oldest when the buffer is full.
pub fn remember(line: String) {
    if let Ok(mut lines) = RECENT.lock() {
        if lines.len() == RECENT_LINES {
            lines.pop_front();
        }
        lines.push_back(line);
    }
}

/// A layer that keeps one line for every event it sees. Put it behind the same filter as the sinks.
#[derive(Clone, Copy, Debug, Default)]
pub struct RecentLayer;

impl<S: Subscriber> Layer<S> for RecentLayer {
    fn on_event(&self, event: &Event<'_>, _cx: Context<'_, S>) {
        remember(event_line(event));
    }
}

/// Formats an event as `LEVEL target: message`.
#[must_use]
pub fn event_line(event: &Event<'_>) -> String {
    let mut message = Message(String::new());
    event.record(&mut message);
    let meta = event.metadata();
    format!("{} {}: {}", meta.level(), meta.target(), message.0)
}

/// Collects the text of the `message` field of an event.
struct Message(String);

impl Visit for Message {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
}

#[cfg(test)]
mod tests;
