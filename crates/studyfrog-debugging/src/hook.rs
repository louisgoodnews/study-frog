//! The panic hook: writes a crash report, logs the panic, then runs the hook installed before it.

use std::io;
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use studyfrog_logging::error;

use crate::crash::{CrashReport, write};

/// What the panic hook needs to know about the application.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookSettings {
    /// Directory that receives crash reports.
    pub report_dir: PathBuf,
    /// Application version, copied into each report.
    pub version: String,
    /// Command-line arguments, copied into each report.
    pub arguments: Vec<String>,
    /// The logging configuration in effect, as text, copied into each report.
    pub config: String,
}

/// Installs the panic hook.
///
/// After this call, every panic writes a crash report to `settings.report_dir`, logs an error
/// through the logging crate, and then runs the hook that was installed before. The panic still
/// unwinds as it would have without the hook.
pub fn install(settings: HookSettings) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        record_panic(info, &settings);
        previous(info);
    }));
}

/// Writes the crash report for one panic and logs where it went, or why it could not be written.
fn record_panic(info: &PanicHookInfo<'_>, settings: &HookSettings) {
    let report = report_of(info, settings);
    match write(&settings.report_dir, &report, std::process::id()) {
        Ok(path) => log_written(&path, &report.message),
        Err(problem) => log_unwritten(&problem, &report.message),
    }
}

/// Logs a panic whose report was written to `path`. One log call per function keeps clippy's
/// cognitive complexity low, since each `tracing` macro counts heavily on Linux.
fn log_written(path: &Path, message: &str) {
    error!(report = %path.display(), "panic: {message}");
}

/// Logs a panic whose report could not be written.
fn log_unwritten(problem: &io::Error, message: &str) {
    error!(%problem, "panic, and its report could not be written: {message}");
}

/// Builds the crash report for one panic from the hook's information.
#[must_use]
pub fn report_of(info: &PanicHookInfo<'_>, settings: &HookSettings) -> CrashReport {
    let payload = info.payload();
    let message = payload
        .downcast_ref::<&str>()
        .map(|text| text.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "panic with a non-text payload".to_string());
    let location = info.location().map_or_else(
        || "unknown location".to_string(),
        |place| format!("{}:{}:{}", place.file(), place.line(), place.column()),
    );
    CrashReport {
        version: settings.version.clone(),
        unix_seconds: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs()),
        arguments: settings.arguments.clone(),
        config: settings.config.clone(),
        recent: studyfrog_logging::recent_lines(),
        message,
        location,
        backtrace: std::backtrace::Backtrace::force_capture().to_string(),
    }
}
