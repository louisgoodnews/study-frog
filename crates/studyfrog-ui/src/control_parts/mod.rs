//! The parts of the control snapshot that describe one screen: the item page, the open dialog,
//! the rehearsal and the library list. Pure.

use serde_json::{Value, json};
use studyfrog_core::plan::item_kind_name;
use studyfrog_core::run::{run_mode_name, run_state_name};
use studyfrog_core::status::status_name;
use studyfrog_rehearsal::session::{ItemPhase, current_item};
use crate::control_state::ulid;
use crate::editor::{Editor, is_dirty};
use crate::modal_types::Modal;
use crate::run_state::RunView;
use crate::setup::{Preview, preset_name, preset_of};
use crate::state::{Screen, State};

mod max_rows;
mod classroom_json;

pub use max_rows::*;
pub use classroom_json::*;
