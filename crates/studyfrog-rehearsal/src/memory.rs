//! Memory Mode state machine (STORY-0173): two-turn flips, match or mismatch, a mismatch display
//! delay, move and streak counters, and an optional time limit. Pure: the caller supplies the clock
//! as elapsed milliseconds and feeds in flips.

mod flip;
mod outcome;
mod session;
mod timer;

pub use flip::flip_tile;
pub use outcome::{FlipError, MemoryOutcome};
pub use session::{MemorySession, new_memory_session};
pub use timer::tick_memory_timer;
