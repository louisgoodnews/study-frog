//! Setup screen state and its update logic. The form itself is in [`crate::setup_form`].
//! Pure: no egui, no I/O.

use crate::effect::EffectRehearsal;
use crate::msg::MsgRehearsal;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::run_state::RunView;
use crate::state::State;
pub mod bio;
pub mod case;
pub mod games;
pub mod games_load;
pub mod math;
pub mod memory;
pub mod memory_deck;
pub mod memory_flip;
pub mod memory_layout;
pub mod mock_exam;
pub mod stack_source;
pub use crate::setup_form::{
    Preset, SetupEdit, SetupForm, apply_edit, form_for_preset, plan_from_form,
};

mod preview;
mod start_setup_in_place;

pub use preview::*;
pub(crate) use start_setup_in_place::*;
