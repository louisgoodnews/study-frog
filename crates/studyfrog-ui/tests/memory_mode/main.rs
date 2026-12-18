#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Memory mode: the grid's shape and the game's state (start, load, flip, clock, close).

use studyfrog_rehearsal::memory::MemoryOutcome;
use studyfrog_rehearsal::memory_summary::MemoryTimer;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::effect::EffectBrowse;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::setup::memory::{MemoryMsg, MemoryUi};
use studyfrog_ui::setup::memory_layout::{CARD_ASPECT, GAP, grid_for, grid_height, grid_width};
use studyfrog_ui::state::{Selection, State};
use studyfrog_ui::update::update;

mod cards;
mod close_removes_the_game;
#[allow(unused_imports)]
use close_removes_the_game::*;

use cards::*;
