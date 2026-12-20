//! Changing many items at once from the library: status, priority, difficulty, tags, stack, delete.
//! Every call gives back a snapshot of the files it touched, so it can be undone as one step.

mod apply;
mod doc_edit;
mod files;
mod item;
mod trash_items;
mod types;
mod undo;

pub use apply::bulk_apply;
pub use types::{BulkDone, BulkEdit, Snapshot};
pub use undo::bulk_undo;
