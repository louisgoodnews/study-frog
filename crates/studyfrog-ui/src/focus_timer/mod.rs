//! The focus timer (STORY-0112, `docs/specs/focus-timer.md`): work and break phases on the shell's
//! monotonic clock (`State::now`), so every step is deterministic. Pure.

pub use crate::focus_ui::FocusMsg;

mod phase;
mod start;

pub use phase::*;
pub use start::*;
