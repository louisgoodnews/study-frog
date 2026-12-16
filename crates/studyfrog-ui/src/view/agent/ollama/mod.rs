//! The local-model panel on the assistant's Connections tab (STORY-0206): check this computer and
//! Ollama, the status, the suggestions, the guide, and the test before a model is used.

mod audit;

use eframe::egui::{self, RichText};
use studyfrog_service::ollama::client::{OllamaState, OllamaStatus};

use self::audit as parts;
use crate::agent_types::AgentMsg;
use crate::agent_types::ollama::{LOCAL_NAME, OllamaMsg, Snapshot};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;

mod panel;
mod show;
mod status;

pub use self::panel::panel;
use self::panel::send;
use self::show::show;
use self::status::status_line;
