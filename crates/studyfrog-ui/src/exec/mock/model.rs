//! Calls the model for a mock exam: one user message under a system prompt, over the worker's
//! transport. Refused in a build without a network or without a config folder.

use studyfrog_agent::provider::{Message, Provider, Role};
use studyfrog_service::agent::{Ask, ask};

use crate::exec::Worker;
use crate::view::help::tr;

/// Sends the system and user text to the provider and returns the reply, or why it failed.
pub(super) fn model_call(
    w: &Worker,
    p: &Provider,
    now_ms: i64,
    system: &str,
    user: &str,
) -> Result<String, String> {
    let (Some(transport), Some(config_dir)) = (w.transport, w.config_dir.clone()) else {
        return Err(tr("ui-exec-no-model-transport"));
    };
    let log = w.state_dir.clone();
    let ctx = Ask {
        config_dir: &config_dir,
        log_dir: log.as_deref(),
        now_ms,
    };
    let messages = [Message {
        role: Role::User,
        content: user.to_owned(),
    }];
    ask(transport, p, ctx, system, &messages)
}
