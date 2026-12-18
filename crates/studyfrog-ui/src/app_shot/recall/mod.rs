//! Screens of the active-recall workflows for `--screenshot` (EPIC-035): `extract:<ULID>` (a note's page with
//! its sync preview open), `focus` (the timer running on the home screen) and `focus-done` (a finished
//! work block with its card). Also the memory game's demo screens (`memory-demo`, `memory-won`).

use crate::msg::MsgBrowse;
use crate::msg::MsgRehearsal;
use crate::msg::MsgVault;
pub mod mock;
use crate::effect::Effect;
use crate::model::{Model, apply};
use crate::msg::Msg;
use crate::recall_types::RecallMsg;
use crate::state::Screen;

mod setup;
mod memory_won;

pub use setup::*;
pub use memory_won::*;
