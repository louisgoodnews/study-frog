//! The application logs: one text line and one JSON line per event, with size-based rotation.
//!
//! Rotation keeps the live file and up to [`ARCHIVES`] older ones (`studyfrog.log.1` is the newest).
//! The files live in the folder given by `studyfrog_config::home`.

use std::fs::{self, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde_json::json;
use studyfrog_core::time::UnixMs;
use studyfrog_md::rfc3339::format_rfc3339;

/// Size at which a log file is rotated: 5 MB.
pub const MAX_BYTES: u64 = 5 * 1024 * 1024;
/// Older files kept beside the live one.
pub const ARCHIVES: usize = 3;

/// One event to log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogEvent<'a> {
    /// When it happened.
    pub at: UnixMs,
    /// `info`, `warn` or `error`.
    pub level: &'a str,
    /// Where it came from, such as `notice` or `worker`.
    pub source: &'a str,
    /// The message, one line.
    pub text: &'a str,
}

/// The text form: `2026-11-06T10:00:00Z [warn] notice: the message`.
pub fn text_line(e: &LogEvent) -> String {
    let at = format_rfc3339(e.at).unwrap_or_else(|| e.at.0.to_string());
    format!(
        "{at} [{}] {}: {}\n",
        e.level,
        e.source,
        e.text.replace(['\n', '\r'], " ")
    )
}

/// The JSON Lines form, with the same fields.
pub fn json_line(e: &LogEvent) -> String {
    let at = format_rfc3339(e.at).unwrap_or_else(|| e.at.0.to_string());
    let value = json!({
        "at": at,
        "level": e.level,
        "source": e.source,
        "text": e.text,
    });
    format!("{value}\n")
}

/// Path of archive `n` (1 is the newest) of `live`.
fn archive(live: &Path, n: usize) -> PathBuf {
    let mut name = live.as_os_str().to_owned();
    name.push(format!(".{n}"));
    PathBuf::from(name)
}

/// Shift the archives up by one and move the live file to `.1`. The oldest archive is dropped.
pub fn rotate(live: &Path) -> io::Result<()> {
    let oldest = archive(live, ARCHIVES);
    if oldest.exists() {
        fs::remove_file(&oldest)?;
    }
    for n in (1..ARCHIVES).rev() {
        let from = archive(live, n);
        if from.exists() {
            fs::rename(&from, archive(live, n + 1))?;
        }
    }
    fs::rename(live, archive(live, 1))
}

/// Append `line` to `live`, creating the folder and rotating first when the file would grow past `max`.
pub fn append(live: &Path, line: &str, max: u64) -> io::Result<()> {
    if let Some(dir) = live.parent() {
        fs::create_dir_all(dir)?;
    }
    let size = fs::metadata(live).map_or(0, |m| m.len());
    if size > 0 && size + line.len() as u64 > max {
        rotate(live)?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(live)?;
    file.write_all(line.as_bytes())
}

/// The last `n` lines of `live`, oldest first. A missing file has no lines.
pub fn tail(live: &Path, n: usize) -> io::Result<Vec<String>> {
    let mut file = match fs::File::open(live) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let len = file.metadata()?.len();
    // Read at most the end of the file, enough for `n` lines of a typical length.
    let want = (n as u64).saturating_mul(512).min(len);
    file.seek(SeekFrom::Start(len - want))?;
    let mut buf = String::new();
    file.read_to_string(&mut buf)?;
    let mut lines: Vec<String> = buf.lines().map(str::to_owned).collect();
    if want < len && !lines.is_empty() {
        // The first line may be cut in the middle; it is not a whole line.
        lines.remove(0);
    }
    let skip = lines.len().saturating_sub(n);
    Ok(lines.split_off(skip))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(text: &str) -> LogEvent<'_> {
        LogEvent {
            at: UnixMs(0),
            level: "info",
            source: "notice",
            text,
        }
    }

    #[test]
    fn text_line_is_one_line_with_level_and_source() {
        let line = text_line(&event("a\nb"));
        assert_eq!(line.matches('\n').count(), 1);
        assert!(line.contains("[info] notice: a b"));
    }

    #[test]
    fn json_line_round_trips_fields() {
        let line = json_line(&event("say \"hi\""));
        let v: serde_json::Value = serde_json::from_str(line.trim()).unwrap();
        assert_eq!(v["text"], "say \"hi\"");
        assert_eq!(v["level"], "info");
    }

    #[test]
    fn append_rotates_and_keeps_archives() {
        let dir = tempfile_dir("rotate");
        let live = dir.join("studyfrog.log");
        for i in 0..6 {
            append(&live, &format!("{i:0>10}\n"), 40).unwrap();
        }
        assert!(live.exists());
        assert!(archive(&live, 1).exists());
        assert!(!archive(&live, ARCHIVES + 1).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn tail_returns_the_last_lines_in_order() {
        let dir = tempfile_dir("tail");
        let live = dir.join("console.jsonl");
        for i in 0..10 {
            append(&live, &format!("line {i}\n"), MAX_BYTES).unwrap();
        }
        assert_eq!(tail(&live, 3).unwrap(), vec!["line 7", "line 8", "line 9"]);
        assert_eq!(tail(&dir.join("missing"), 3).unwrap(), Vec::<String>::new());
        let _ = fs::remove_dir_all(&dir);
    }

    fn tempfile_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("studyfrog-logs-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }
}
