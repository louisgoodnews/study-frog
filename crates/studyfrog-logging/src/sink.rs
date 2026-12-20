//! The file sink: a rolling appender behind a non-blocking writer.

use tracing_appender::non_blocking::{NonBlocking, WorkerGuard};
use tracing_appender::rolling::{Builder, RollingFileAppender, Rotation as Roll};

use self::size::{SizeWriter, size_writer};
use crate::config::{FileConfig, Rotation, SIZE_LIMIT_BYTES};
use crate::error::InitError;

/// Maps a configured time rotation to the appender's rotation. `None` for size rotation, which the
/// appender does not do.
#[must_use]
pub fn roll_of(rotation: Rotation) -> Option<Roll> {
    match rotation {
        Rotation::Minutely => Some(Roll::MINUTELY),
        Rotation::Hourly => Some(Roll::HOURLY),
        Rotation::Daily => Some(Roll::DAILY),
        Rotation::Size => None,
        Rotation::Never => Some(Roll::NEVER),
    }
}

/// Opens a file that rolls over on a time schedule.
fn open_rolling(file: &FileConfig, roll: Roll) -> Result<RollingFileAppender, InitError> {
    Builder::new()
        .rotation(roll)
        .filename_prefix(file.prefix.clone())
        .max_log_files(file.keep)
        .build(&file.directory)
        .map_err(|error| InitError::File(error.to_string()))
}

/// Opens a file that starts a new one once it reaches [`SIZE_LIMIT_BYTES`].
fn open_sized(file: &FileConfig) -> Result<SizeWriter, InitError> {
    size_writer(&file.directory, &file.prefix, file.keep, SIZE_LIMIT_BYTES)
        .map_err(|error| InitError::File(error.to_string()))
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
    match roll_of(file.rotation) {
        Some(roll) => Ok(tracing_appender::non_blocking(open_rolling(file, roll)?)),
        None => Ok(tracing_appender::non_blocking(open_sized(file)?)),
    }
}

mod size;

#[cfg(test)]
mod tests;
