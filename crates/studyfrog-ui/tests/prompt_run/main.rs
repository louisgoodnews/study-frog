#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0207: a standard prompt through the assistant: shown before it is sent, sent only after Send, the answer
//! imported through the preview, the problems sent back the same way.

use studyfrog_ui::effect::EffectAssistant;
#[path = "../common/mod.rs"]
mod common;
use common::flow::opened;
use studyfrog_agent::provider::{Protocol, Provider, Role};
use studyfrog_service::agent::Connections;
use studyfrog_ui::agent_types::{AgentMsg, ChatPurpose};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::prompt_run::PromptRunMsg;
use studyfrog_ui::prompts_ui::PromptsMsg;
use studyfrog_ui::state::Screen;

mod run;
mod the_answer_is_imported_through_the_preview_and_its_problems_go_back_after_send;
mod the_questions_are_answered_and_the_file_is_not_read_again;
#[allow(unused_imports)]
use the_answer_is_imported_through_the_preview_and_its_problems_go_back_after_send::*;

use run::*;
