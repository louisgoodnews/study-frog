//! The checked model of the scripts file: the access levels, one valid job and the whole file.

use crate::scripting::cron::Cron;

/// What a script's control socket lets through (the per-script form of the control policy).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Access {
    /// Read and navigate only.
    Read,
    /// Also create, edit, move, rehearse, import and export.
    Write,
    /// Also delete (`allow_destructive = true`).
    Destructive,
}

/// The word for an access level.
pub fn access_name(a: Access) -> &'static str {
    match a {
        Access::Read => "read",
        Access::Write => "write",
        Access::Destructive => "destructive",
    }
}

/// One valid job.
#[derive(Debug, Clone, PartialEq)]
pub struct ScriptJob {
    /// Unique name.
    pub name: String,
    /// The script, relative to the scripts folder.
    pub script: String,
    /// Arguments after the script.
    pub args: Vec<String>,
    /// When it runs by the clock, and the text it was given as.
    pub schedule: Option<(Cron, String)>,
    /// Lifecycle events that start it.
    pub on: Vec<String>,
    /// Seconds before it is killed.
    pub timeout_secs: u64,
    /// What its socket lets through.
    pub access: Access,
    /// Switched on.
    pub enabled: bool,
}

/// The whole file: valid jobs, why the others were left out, and the Python to use.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScriptsConfig {
    /// Valid jobs, in file order.
    pub jobs: Vec<ScriptJob>,
    /// One line per entry (or the file) that could not be used.
    pub errors: Vec<String>,
    /// The interpreter for `.py` scripts (`python = "..."`, default `python3`).
    pub python: String,
}
