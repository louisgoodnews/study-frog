//! The file sink: a rolling appender behind a non-blocking writer.

use tracing_appender::non_blocking::{NonBlocking, WorkerGuard};
use tracing_appender::rolling::{Builder, Rotation as Roll};

use crate::config::{FileConfig, Rotation};
use crate::error::InitError;

/// Maps a configured rotation to the appender's rotation.
#[must_use]
pub fn roll_of(rotation: Rotation) -> Roll {
    match rotation {
        Rotation::Minutely => Roll::MINUTELY,
        Rotation::Hourly => Roll::HOURLY,
        Rotation::Daily => Roll::DAILY,
        Rotation::Never => Roll::NEVER,
    }
}

/// Opens the rolling file writer.
///
/// Events are written by a background thread. The writer is lossy: when its queue is full, events
/// are dropped rather than blocking the caller. The returned guard must be kept alive.
///
/// # Errors
///
/// Returns [`InitError::File`] when `keep` is zero or the directory cannot be created.
pub fn open_file(file: &FileConfig) -> Result<(NonBlocking, WorkerGuard), InitError> {
    if file.keep == 0 {
        return Err(InitError::File("keep must be at least 1".to_string()));
    }
    let appender = Builder::new()
        .rotation(roll_of(file.rotation))
        .filename_prefix(file.prefix.clone())
        .max_log_files(file.keep)
        .build(&file.directory)
        .map_err(|error| InitError::File(error.to_string()))?;
    Ok(tracing_appender::non_blocking(appender))
}

#[cfg(test)]
mod tests;
