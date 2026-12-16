//! Scope picker, filter selector, pair-count controls, HUD, and honest empty state for Match mode (EPIC-075).
//!
//! Complies with Invariant P1: zero inherent impl blocks; all logic in free functions.

mod controls;
mod empty;
mod hud;

pub(super) use self::controls::draw_controls;
pub(super) use self::empty::draw_empty_state;
pub(super) use self::hud::draw_hud;
