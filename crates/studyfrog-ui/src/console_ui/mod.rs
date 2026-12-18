//! The Console screen (STORY-0133): control commands and `script run|list` typed by hand, answers,
//! script output and lifecycle events as they arrive. Pure: lines go out through `outbox`, which the
//! window's glue (`console_link`) sends to its own control protocol, and come back as `Line`.

pub mod jobs;
pub mod lines;
use crate::console_ui::lines::entries_of;
use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, State};

mod consoleeffect;
mod apply_console;

pub use consoleeffect::*;
pub use apply_console::*;
