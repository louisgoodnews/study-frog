//! Writing the notices the user sees to the application logs (`studyfrog.log` and `console.jsonl`).

use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

use studyfrog_config::home::LogFiles;
use studyfrog_core::time::UnixMs;
use studyfrog_service::logs::{LogEvent, MAX_BYTES, append, json_line, text_line};

use crate::state::{Notice, NoticeKind};

/// Now, in milliseconds since the Unix epoch.
pub fn now_ms() -> UnixMs {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
    UnixMs(ms)
}

fn level(kind: NoticeKind) -> &'static str {
    match kind {
        NoticeKind::Info => "info",
        NoticeKind::Error => "error",
    }
}

/// Append one notice to both log files.
pub fn log_notice(files: &LogFiles, notice: &Notice, at: UnixMs) -> io::Result<()> {
    let event = LogEvent {
        at,
        level: level(notice.kind),
        source: "notice",
        text: &notice.text,
    };
    append(&files.text, &text_line(&event), MAX_BYTES)?;
    append(&files.jsonl, &json_line(&event), MAX_BYTES)
}

/// Log the notice on screen when it is not the one logged last. `last` remembers the text of that one.
pub fn log_if_new(files: &LogFiles, shown: Option<&Notice>, last: &mut Option<String>) {
    let text = shown.map(|n| n.text.clone());
    if text == *last {
        return;
    }
    *last = text;
    if let Some(notice) = shown {
        let _ = log_notice(files, notice, now_ms());
    }
}
