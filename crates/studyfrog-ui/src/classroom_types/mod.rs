//! Classroom screen state, messages and effects as plain data (EPIC-068, TASK-0293). The reducer is in
//! `classroom_ui`, the worker side in `exec_classroom`, and the drawing in `view/classroom*`.

use studyfrog_agent::provider::Provider;
use studyfrog_core::classroom::{ClassroomSession, Owner, Participant, SourceRef};
use studyfrog_core::uid::Uid;
use studyfrog_service::classroom_task::Assignees;
mod saved_types;
pub use saved_types::{SavedEffect, SavedMsg, SavedSession};

mod classroomsection;
mod classroomeffect;

pub use classroomsection::*;
pub use classroomeffect::*;
