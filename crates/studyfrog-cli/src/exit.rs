//! Exit codes. Every command uses the same meanings, so scripts can rely on them.

/// The outcome classes a command can end in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    /// The command did what it was asked.
    Success,
    /// The command ran but failed, for example a missing file or a failed check.
    Failure,
    /// The command line was not valid.
    Usage,
}

/// Returns the process exit code for an outcome class: 0, 1 or 2.
#[must_use]
pub fn code(exit: Exit) -> i32 {
    match exit {
        Exit::Success => 0,
        Exit::Failure => 1,
        Exit::Usage => 2,
    }
}

#[cfg(test)]
mod tests;
