//! The scheduled and event-bound jobs in the app (STORY-0151): the job list from `scripts.toml`, each job's next run,
//! its enabled state and events, its history, a save that is checked before it is written, and runs by hand (the
//! Console runs them, so a manual run is the same as a typed `script run`). Pure: the file is read and written by
//! effects.

use studyfrog_service::scripting::config::Access;
use studyfrog_service::scripting::jobs::JobRow;
use crate::console_ui::ConsoleEffect;
use crate::effect::Effect;
use crate::modal::Modal;
use crate::state::State;

mod jobseditor;
mod apply;

pub use jobseditor::*;
pub(super) use apply::*;
