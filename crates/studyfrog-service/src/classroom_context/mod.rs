//! The pieces a classroom turn is built from (STORY-0209, TASK-0290): loading and saving a session,
//! the lecture window the context budgeter lets through, and the persona of a simulated student.
//! Each saved turn is written to the store before the next one is generated.

use crate::session::{ServiceError, VaultSession};
use studyfrog_agent::lecture_budget::{chars_for_tokens, pack};
use studyfrog_agent::lecture_prompt::Line;
use studyfrog_agent::lecture_student::{PRESET_PERSONAS, Persona};
use studyfrog_core::classroom::{
    Assignment, ClassroomError, ClassroomSession, Owner, Participant, Submission,
};
use studyfrog_core::classroom_ops::participant_name;
use studyfrog_core::uid::Uid;
use studyfrog_store::classroom_store::{load_session, update_session};

mod lecture_budget_tokens;
mod persona_of;

pub use lecture_budget_tokens::*;
pub use persona_of::*;
