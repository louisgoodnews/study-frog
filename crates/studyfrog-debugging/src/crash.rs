//! Crash reports: a plain-text record of one panic, written to disk.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;

/// Everything a crash report records about one panic.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CrashReport {
    /// The version of the application that panicked.
    pub version: String,
    /// Seconds since the Unix epoch when the panic happened.
    pub unix_seconds: u64,
    /// The command-line arguments of the process.
    pub arguments: Vec<String>,
    /// The logging configuration in effect, as text (JSON).
    pub config: String,
    /// The most recent log lines, oldest first.
    pub recent: Vec<String>,
    /// The panic message.
    pub message: String,
    /// Where the panic happened, as `file:line:column`.
    pub location: String,
    /// The backtrace captured inside the panic hook.
    pub backtrace: String,
}

/// Renders a report as plain text with a fixed layout, so reports are easy to read and to diff.
#[must_use]
pub fn render(report: &CrashReport) -> String {
    format!(
        "crash report\nversion: {}\nunix_seconds: {}\narguments: {}\nlocation: {}\nmessage: {}\n\nconfig:\n{}\n\nrecent log lines:\n{}\nbacktrace:\n{}\n",
        report.version,
        report.unix_seconds,
        report.arguments.join(" "),
        report.location,
        report.message,
        report.config,
        report
            .recent
            .iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>(),
        report.backtrace,
    )
}

/// Returns the file name for a report: `crash-<unix seconds>-<process id>.txt`.
#[must_use]
pub fn file_name(unix_seconds: u64, process_id: u32) -> String {
    format!("crash-{unix_seconds}-{process_id}.txt")
}

/// Writes `report` into `dir`, creating the directory when needed, and returns the file path.
///
/// # Errors
///
/// Returns the I/O error when the directory or the file cannot be written.
pub fn write(dir: &Path, report: &CrashReport, process_id: u32) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = dir.join(file_name(report.unix_seconds, process_id));
    fs::write(&path, render(report))?;
    Ok(path)
}

/// Lists the crash reports in `dir`, sorted by file name. A missing directory has none.
///
/// # Errors
///
/// Returns the I/O error when the directory exists but cannot be read.
pub fn list(dir: &Path) -> io::Result<Vec<PathBuf>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("crash-") && name.ends_with(".txt"))
        })
        .collect();
    paths.sort();
    Ok(paths)
}

#[cfg(test)]
mod tests;
