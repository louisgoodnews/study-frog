//! Screenshot setups for the mock exam: an exam made offline, and a graded one.

use crate::msg::MsgRehearsal;
use crate::effect::Effect;
use crate::model::{Model, apply};
use crate::msg::Msg;
use crate::state::Screen;

mod mock_demo;
mod learn_editor_demo;

pub use mock_demo::*;
pub use learn_editor_demo::*;
