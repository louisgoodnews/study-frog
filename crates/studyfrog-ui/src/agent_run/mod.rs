//! Sending a wiki request, reading its answer and running an exam: the steps of the assistant screen
//! that talk to a model. Pure.

use crate::effect::EffectAssistant;
use studyfrog_agent::exam::{exam_system, parse_results, without_results};
use studyfrog_agent::provider::{Message, Role, is_local};
use studyfrog_agent::wiki::{wiki_system, wiki_user};
use crate::agent_types::{
    AgentState, ChatPurpose, ExamState, Pending, Reviewing, selected_provider,
};
use crate::agent_ui::{fail_in_place, need_provider, with_in_place};
use crate::effect::Effect;
use crate::state::State;

mod prepared;
mod exam_replied;

pub(crate) use prepared::*;
pub(crate) use exam_replied::*;
