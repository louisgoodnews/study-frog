//! Selecting rows of the library, changing them together, undoing that, and the saved filters. Pure.

use crate::effect::Effect;
use crate::library_search::SearchMode;
use crate::state::{Notice, NoticeKind, State, VaultInfo};
use studyfrog_config::filters::SavedFilter;
use studyfrog_core::uid::Uid;
use studyfrog_service::bulk::{BulkDone, BulkEdit, Snapshot};
/// The bulk actions on the library selection.
mod apply;
pub(crate) use apply::apply;

mod libraryeffect;
mod save_current;

pub use libraryeffect::*;
pub use save_current::*;
