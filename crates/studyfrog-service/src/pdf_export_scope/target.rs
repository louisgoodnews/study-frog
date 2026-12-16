//! The resolved scope of one export: its title, optional description and item UIDs.

use studyfrog_core::uid::Uid;

/// The resolved scope of an export: document title, optional description, and ordered item UIDs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetScope {
    /// Document or stack title.
    pub title: String,
    /// Stack description (from `_stack.md` if available).
    pub description: Option<String>,
    /// Distinct item UIDs in deterministic order.
    pub uids: Vec<Uid>,
}
