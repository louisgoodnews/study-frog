//! Data types for the Folders view (Obsidian-like file explorer, TASK-0204).

use std::collections::BTreeSet;
use studyfrog_service::folder_ops::{DeletePlan, MovePlan};
use crate::folders_browse::{BrowseMsg, FoldersViewMode};
pub use crate::folders_nav::{FoldersKey, NewFolderForm};

mod sortorder;
mod foldereffect;

pub use sortorder::*;
pub use foldereffect::*;
