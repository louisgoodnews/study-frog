//! The result of an import.

use crate::session::VaultInfo;

/// What an import wrote.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportDone {
    /// Items written as new.
    pub created: usize,
    /// Existing items overwritten.
    pub replaced: usize,
    /// Items left out (duplicates skipped, errors).
    pub skipped: usize,
    /// Things worth telling the user.
    pub notes: Vec<String>,
    /// The vault afterwards.
    pub info: VaultInfo,
}
