//! Writing the user's own help pages: new, copied from a supplied page, edited, renamed and deleted. Pure.

use studyfrog_service::help::{PageRef, UserPage, title_of};
use studyfrog_service::help_user::{free_name, name_problem};
use crate::effect::Effect;
use crate::help_types::{HelpEffect, HelpMsg, PageEdit};
use crate::help_ui::{current, show, text_of};
use crate::state::{Notice, NoticeKind, State};

mod apply;
mod saved;

pub(crate) use apply::*;
pub(super) use saved::*;
