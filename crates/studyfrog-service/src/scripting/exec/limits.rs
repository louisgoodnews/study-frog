//! The bounds of a run: how much output is kept and how long the output is still read afterwards.

use std::time::Duration;

/// Bytes of each output stream that are kept; the rest is read and dropped.
pub const MAX_OUTPUT: usize = 64 * 1024;
/// How long the output is still read after the script ended.
pub(super) const OUTPUT_GRACE: Duration = Duration::from_millis(500);
