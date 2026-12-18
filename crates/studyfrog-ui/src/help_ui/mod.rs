//! Reading help: which page opens for which screen, following links, going back and searching. Pure.

use studyfrog_md::blocks::parse_blocks;
use studyfrog_service::help::{PAGES, PageRef, resolve, search, supplied};
use crate::effect::Effect;
pub use crate::help_types::{HelpEffect, HelpMsg, HelpState};
use crate::state::{Notice, NoticeKind, Screen, State};
/// Chooses the help page for the current screen.
mod page_for;
pub use page_for::page_for;

mod first_page;
mod apply;

pub use first_page::*;
pub use apply::*;
