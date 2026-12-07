//! Installs the global subscriber described by a [`LogConfig`].

use std::io::{self, IsTerminal};

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::layer::{Layer, SubscriberExt};
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Registry, fmt};

use crate::config::{Format, LogConfig};
use crate::directive::parse_directives;
use crate::error::InitError;
use crate::filter::ScopeFilter;
use crate::handle::{LogHandle, open};
use crate::level::parse_level;
use crate::live::LiveFilter;
use crate::recent::RecentLayer;
use crate::redact::{RedactingFields, RedactingJson};
use crate::sink::open_file;

/// Keeps the file writer alive and gives access to the level rules. Drop it at the end of the
/// program, so pending events are flushed.
#[must_use = "dropping the guard stops file logging and flushes pending events"]
pub struct Guard {
    /// The background writer of the file sink, when a file sink is configured.
    pub worker: Option<WorkerGuard>,
    /// Changes the level rules of the running subscriber.
    pub handle: LogHandle,
}

/// Installs the global subscriber for `config`.
///
/// # Errors
///
/// Returns [`InitError`] for an invalid level or directive, an unusable log file, or a second call
/// in the same process.
pub fn init(config: &LogConfig) -> Result<Guard, InitError> {
    let default =
        parse_level(&config.level).ok_or_else(|| InitError::Level(config.level.clone()))?;
    let handle = open(ScopeFilter {
        rules: parse_directives(&config.directives)?,
        default,
    });
    let live = LiveFilter {
        shared: handle.shared.clone(),
    };
    let (writer, worker) = match &config.file {
        Some(file) => {
            let (writer, worker) = open_file(file)?;
            (Some(writer), Some(worker))
        }
        None => (None, None),
    };

    let text_fields = RedactingFields {
        names: config.redact.clone(),
    };
    let json_format = RedactingJson {
        names: config.redact.clone(),
    };
    let console_text = (config.console && config.format == Format::Human).then(|| {
        fmt::layer()
            .fmt_fields(text_fields.clone())
            .with_ansi(io::stderr().is_terminal())
            .with_writer(io::stderr)
            .with_filter(live.clone())
    });
    let console_json = (config.console && config.format == Format::Json).then(|| {
        fmt::layer()
            .fmt_fields(text_fields.clone())
            .event_format(json_format.clone())
            .with_writer(io::stderr)
            .with_filter(live.clone())
    });
    let file_text = writer
        .clone()
        .filter(|_| config.format == Format::Human)
        .map(|w| {
            fmt::layer()
                .fmt_fields(text_fields.clone())
                .with_ansi(false)
                .with_writer(w)
                .with_filter(live.clone())
        });
    let file_json = writer.filter(|_| config.format == Format::Json).map(|w| {
        fmt::layer()
            .fmt_fields(text_fields.clone())
            .event_format(json_format.clone())
            .with_writer(w)
            .with_filter(live.clone())
    });

    Registry::default()
        .with(console_text)
        .with(console_json)
        .with(file_text)
        .with(file_json)
        .with(RecentLayer.with_filter(live.clone()))
        .try_init()
        .map_err(|_| InitError::AlreadyInitialised)?;
    Ok(Guard { worker, handle })
}
