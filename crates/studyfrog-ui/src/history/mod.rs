//! Where the user has been: screens, stacks and items, with Back, Forward and a list to jump to any of them, like a
//! browser's history. A place is noted after every update that changed where the user is, so no screen has to
//! remember to report. Pure; kept for the session (a new vault starts a new history).

use crate::msg::MsgBrowse;
use studyfrog_core::uid::Uid;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::{Screen, Selection, State};
/// Moving through the navigation history.
mod go;
use go::go_in_place;

mod max;
mod record;

pub use max::*;
pub use record::*;
