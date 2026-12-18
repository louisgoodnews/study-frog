//! Command-line access to the application's own files: `--print-paths` lists where they are and
//! `logs [--tail N] [--follow] [--json]` shows the application log, and `ctl <command>` sends a
//! control request to a running instance.

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use std::time::Duration;
use studyfrog_config::paths::{AppPaths, LOG_JSON_FILE, LOG_TEXT_FILE};
use studyfrog_service::logging::tail_lines;
use crate::runtime::paths;
#[cfg(test)]
mod tests;

mod default_tail;
mod run;

pub use default_tail::*;
pub use run::*;
