//! Applying a prompt-run message to the state: the prompt, the attachment and the reply.

use super::graph_run;
use super::{PromptRunMsg, answer, failed, import_reply, prepared, replied, send, write_now};
use crate::effect::Effect;
use crate::model::ui_language::label;
use crate::prompts_ui::PromptsEffect;
use crate::state::State;

/// Applies a run step to the state and returns its effects.
pub(super) fn apply(state: &mut State, msg: PromptRunMsg) -> Vec<Effect> {
    match msg {
        PromptRunMsg::Choose(id) => {
            (
                state.prompt_run.prompt,
                state.prompt_run.outgoing,
                state.prompt_run.graph,
            ) = (Some(id), None, None);
            Vec::new()
        }
        PromptRunMsg::GraphPath(text) => {
            (state.prompt_run.graph_path, state.prompt_run.outgoing) = (text, None);
            Vec::new()
        }
        PromptRunMsg::LoadGraph => graph_run::load(state),
        PromptRunMsg::GraphLoaded(result) => graph_run::loaded(state, result),
        PromptRunMsg::Branch(port) => graph_run::choose(state, port),
        PromptRunMsg::Prepare if state.prompt_run.graph.is_some() => graph_run::prepare(state),
        PromptRunMsg::Read(Ok(file)) if state.prompt_run.graph.is_some() => {
            graph_run::compile(state, Some(file))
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
                let msg = label(&state.lang, "ui-agent-prompt-need-both").into_owned();
                failed(state, msg);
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
        PromptRunMsg::Draft(text) => {
            state.prompt_run.draft = text;
            Vec::new()
        }
        PromptRunMsg::Answer => answer(state),
        PromptRunMsg::WriteNow => write_now(state),
        PromptRunMsg::Written(Ok(_)) | PromptRunMsg::AskToFix => Vec::new(), // handled by update
    }
}
