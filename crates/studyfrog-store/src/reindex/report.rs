//! The counts that a reindex reports back.

/// What a reindex did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReindexReport {
    /// Markdown files in the vault.
    pub files: usize,
    /// Skipped because size and mtime matched.
    pub unchanged: usize,
    /// Read but identical in content; only stat data refreshed.
    pub touched: usize,
    /// Parsed successfully and (re)indexed.
    pub indexed: usize,
    /// Recorded as errors (parse failures and duplicate ids).
    pub failed: usize,
    /// Dropped from the index because the file is gone.
    pub removed: usize,
    /// Items moved to another stack because a `_stack.md` appeared or vanished.
    pub restacked: usize,
    /// `_stack.toml` files read again.
    pub configs_updated: usize,
    /// Of those, how many were invalid (their stack falls back to the vault defaults).
    pub configs_invalid: usize,
}
