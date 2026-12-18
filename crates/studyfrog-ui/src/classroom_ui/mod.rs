//! The Classroom screen's reducer (TASK-0293): pure updates to the state and the effects they ask for.
//! Every turn is one effect; while one runs, the controls are held back (`busy`).

use studyfrog_agent::lecture_student::PRESET_PERSONAS;
use studyfrog_agent::provider::Provider;
use studyfrog_core::classroom::{ClassroomSession, Participant, SourceRef};
use studyfrog_core::classroom_ops::is_blank;
use studyfrog_service::classroom_task::Assignees;
pub mod saved;
mod selection;
use crate::classroom_types::{ClassroomEffect, ClassroomMsg};
use crate::effect::Effect;
use crate::state::State;
use selection::check_student;
pub(crate) use selection::{chosen_provider, is_chosen, user_index};

mod max_students;
mod say;

pub use max_students::*;
pub(crate) use say::*;
