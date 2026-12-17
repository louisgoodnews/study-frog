//! Opt-in frame-time capture (`--frame-times FILE`).
//!
//! The recorder is data: a bounded list of samples, the CSV text of them and the summary statistics.
//! [`csv`] and [`summary`] are pure, so they are tested without a window. Only [`finish`] touches the disk.
//! Off by default: the window keeps no recorder unless the flag is given.

use std::borrow::Cow;
use std::fmt::Write as _;
use std::path::PathBuf;

mod max_samples;
mod finish;

pub use max_samples::*;
pub use finish::*;
