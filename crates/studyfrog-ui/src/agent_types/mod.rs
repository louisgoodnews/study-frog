//! The state and messages of the assistant screen (ADR 0009).

pub mod ollama;
pub mod progress;
use studyfrog_agent::exam::ExamItem;
use studyfrog_agent::provider::{Message, Protocol};
use studyfrog_agent::wiki::{ContextItem, Proposal};
use studyfrog_service::agent::Connections;
use studyfrog_service::agent_vault::{Applied, WikiContext};
use crate::state::VaultInfo;
pub use crate::agent_conn_types::{ConnForm, ExamState, FormEdit};
pub use crate::agent_conn::{accepted_changes, selected_provider};

mod agenttab;
mod agentmsg;

pub use agenttab::*;
pub use agentmsg::*;
