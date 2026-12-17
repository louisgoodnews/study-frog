//! The board screen: state and update logic. Pure; every change is a [`BoardOp`] that the executor
//! applies through the service, so the rules (WIP limits, ordering) live in `studyfrog-board`.

use crate::effect::EffectPlanner;
use studyfrog_board::model::{Board, MoveMode, find_card};
use studyfrog_board::ops::BoardOp;
use studyfrog_core::uid::Uid;
use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, State};
pub use crate::kanban_msg::{BoardMsg, CardEdit};

mod model;
mod apply;

pub use model::*;
pub use apply::*;
