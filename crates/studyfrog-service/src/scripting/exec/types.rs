//! The records of a run: what to start, how it ended, and whether it succeeded.

use std::path::PathBuf;
use std::time::Duration;

/// What to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptRun {
    /// The program (`python3`, or the script itself).
    pub program: String,
    /// Its arguments (the script path first when an interpreter runs it).
    pub args: Vec<String>,
    /// The working directory.
    pub cwd: PathBuf,
    /// Variables added to the environment.
    pub env: Vec<(String, String)>,
    /// How long it may run.
    pub timeout: Duration,
}

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ScriptOutcome {
    /// The exit code; `None` when it was killed or could not start.
    pub code: Option<i32>,
    /// It ran over its timeout and was killed.
    pub timed_out: bool,
    /// Why it could not be started.
    pub spawn_error: Option<String>,
    /// Standard output (lossy UTF-8, cut at [`super::MAX_OUTPUT`]).
    pub stdout: String,
    /// Standard error (lossy UTF-8, cut at [`super::MAX_OUTPUT`]).
    pub stderr: String,
    /// How long it ran, in milliseconds.
    pub millis: u64,
}

/// Whether the run succeeded (started, finished in time, exit code 0).
pub fn succeeded(o: &ScriptOutcome) -> bool {
    o.code == Some(0) && !o.timed_out && o.spawn_error.is_none()
}
