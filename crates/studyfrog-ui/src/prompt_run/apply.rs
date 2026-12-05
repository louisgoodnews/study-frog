//! Applying a prompt-run message to the state: the prompt, the attachment and the reply.

use super::{PromptRunMsg, failed, import_reply, prepared, replied, send};
use crate::effect::Effect;
use crate::prompts_ui::PromptsEffect;
use crate::state::State;
use crate::transfer_ui::{Tab, TransferMsg};

/// Applies a run step to the state and returns its effects.
pub(super) fn apply(state: &mut State, msg: PromptRunMsg) -> Vec<Effect> {
    match msg {
        PromptRunMsg::Choose(id) => {
            (state.prompt_run.prompt, state.prompt_run.outgoing) = (Some(id), None);
            Vec::new()
        }
        PromptRunMsg::Path(text) => {
            (state.prompt_run.path, state.prompt_run.outgoing) = (text, None);
            Vec::new()
        }
        PromptRunMsg::Browse => vec![Effect::Prompts(PromptsEffect::Browse)],
        PromptRunMsg::Browsed(Some(path)) => {
            state.prompt_run.path = path;
            Vec::new()
        }
        PromptRunMsg::Browsed(None) => Vec::new(),
        PromptRunMsg::Prepare => {
            let path = state.prompt_run.path.trim().to_owned();
            if state.prompt_run.prompt.is_none() || path.is_empty() {
                failed(state, "Choose a prompt and a file first.");
                return Vec::new();
            }
            (state.prompt_run.busy, state.prompt_run.error) = (true, None);
            vec![Effect::Prompts(PromptsEffect::Read(path))]
        }
        PromptRunMsg::Read(Ok(file)) => prepared(state, file),
        PromptRunMsg::Read(Err(e))
        | PromptRunMsg::Replied(Err(e))
        | PromptRunMsg::Written(Err(e)) => {
            failed(state, e);
            Vec::new()
        }
        PromptRunMsg::Send => send(state),
        PromptRunMsg::Cancel => {
            state.prompt_run.outgoing = None;
            Vec::new()
        }
        PromptRunMsg::Replied(ok) => replied(state, ok),
        PromptRunMsg::ImportReply => import_reply(state),
        PromptRunMsg::Written(Ok(_)) | PromptRunMsg::AskToFix => Vec::new(), // handled by update
    }
}
