//! How a Memory Mode session ended, and why a flip was refused.

/// How a session ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryOutcome {
    /// Every pair was found, in this many milliseconds.
    Completed {
        /// Time taken.
        elapsed_ms: u64,
    },
    /// The time limit ran out first.
    TimedOut,
}

/// Why a flip was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlipError {
    /// The session has ended.
    Finished,
    /// A mismatch is still showing; wait for it to hide.
    Blocked,
    /// No such tile.
    NoSuchTile,
    /// The tile is already face up or matched.
    NotFaceDown,
}
