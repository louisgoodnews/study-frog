//! The words of the `logs` command: how many lines to show, the level, and whether to follow.

use crate::control_cmd::LogsQuery;
use crate::control_words_items::{flag, split_flags};

/// Read the `logs` options.
pub fn logs_query(words: &[String]) -> Result<LogsQuery, String> {
    let (flags, _) = split_flags(words, &["follow", "json"])?;
    let tail = match flag(&flags, "tail") {
        Some(n) => n.parse().map_err(|_| format!("--tail {n}: not a number"))?,
        None => 50,
    };
    let level = flag(&flags, "level").map(str::to_owned);
    if let Some(l) = level
        .as_deref()
        .filter(|l| !matches!(*l, "info" | "warn" | "error"))
    {
        return Err(format!("unknown level {l} (info, warn, error)"));
    }
    let follow = flag(&flags, "follow").is_some();
    Ok(LogsQuery {
        tail,
        follow,
        level,
    })
}
