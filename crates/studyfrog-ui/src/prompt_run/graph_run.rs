//! Running a prompt graph (EPIC-095 slice 5). The graph is compiled to one prompt text and sent once through the prompt
//! run, as a library prompt is. A condition takes the branch of the attached file's type; with no file, the branch the
//! user picked (DEC-0110 Q4 and Q5).

use std::collections::BTreeMap;

use studyfrog_agent::provider::{Message, Role};
use studyfrog_core::prompt_graph::fault_key::key_and_args;
use studyfrog_core::prompt_graph::{GraphError, PromptGraph};
use studyfrog_service::prompt_compile::{compile_prompt, graph_message};

use super::flow::failed;
use super::types::Attachment;
use crate::effect::Effect;
use crate::model::ui_language::{label, label_args};
use crate::prompts_ui::PromptsEffect;
use crate::state::State;

/// Starts reading the graph file at the path the user gave.
pub(super) fn load(state: &mut State) -> Vec<Effect> {
    let path = state.prompt_run.graph_path.trim().to_owned();
    if path.is_empty() {
        let why = label(&state.lang, "graph-run-no-path").into_owned();
        failed(state, why);
        return Vec::new();
    }
    (state.prompt_run.busy, state.prompt_run.error) = (true, None);
    vec![Effect::Prompts(PromptsEffect::ReadGraph(path))]
}

/// Keeps the graph that was read, in place of the prompt; the branches picked for the last graph are cleared.
pub(super) fn loaded(state: &mut State, result: Result<PromptGraph, String>) -> Vec<Effect> {
    match result {
        Err(e) => failed(state, e),
        Ok(graph) => {
            state.prompt_edit = Default::default();
            let run = &mut state.prompt_run;
            (run.graph, run.prompt, run.branches, run.branch_ask, run.outgoing, run.busy, run.error) =
                (
                    Some(graph),
                    None,
                    BTreeMap::new(),
                    None,
                    None,
                    false,
                    None,
                );
        }
    }
    Vec::new()
}

/// Records the branch picked for the condition that asked for one.
pub(super) fn choose(state: &mut State, port: usize) -> Vec<Effect> {
    if let Some(id) = state.prompt_run.branch_ask.take() {
        state.prompt_run.branches.insert(id, port);
    }
    Vec::new()
}

/// Sends the graph with the attached file if one is given in the path, else compiles it on its own.
pub(super) fn prepare(state: &mut State) -> Vec<Effect> {
    let path = state.prompt_run.path.trim().to_owned();
    if path.is_empty() {
        return compile(state, None);
    }
    (state.prompt_run.busy, state.prompt_run.error) = (true, None);
    vec![Effect::Prompts(PromptsEffect::Read(path))]
}

/// Compiles the graph and shows the message to send. A condition with no file and no picked branch asks for one.
pub(super) fn compile(state: &mut State, file: Option<Attachment>) -> Vec<Effect> {
    let Some(graph) = state.prompt_run.graph.clone() else {
        let why = label(&state.lang, "graph-run-no-graph").into_owned();
        failed(state, why);
        return Vec::new();
    };
    let branches = state.prompt_run.branches.clone();
    let name = file.as_ref().map(|f| f.0.clone());
    match compile_prompt(&graph, name.as_deref(), |id| branches.get(id).copied()) {
        Ok(text) => {
            let content = match &file {
                Some((file_name, file_text, _)) => graph_message(&text, file_name, file_text),
                None => text,
            };
            show(state, content, file);
        }
        Err(GraphError::BranchNeeded(id)) => {
            let run = &mut state.prompt_run;
            (run.busy, run.error, run.branch_ask, run.outgoing) = (false, None, Some(id), None);
        }
        Err(e) => {
            let (key, args) = key_and_args(&e);
            let pairs: Vec<(&str, &str)> = args.iter().map(|(k, v)| (*k, v.as_str())).collect();
            let why = label_args(&state.lang, key, &pairs);
            failed(state, why);
        }
    }
    Vec::new()
}

/// Makes the message the one waiting for Send, as a library prompt's run does.
fn show(state: &mut State, content: String, file: Option<Attachment>) {
    let run = &mut state.prompt_run;
    run.outgoing = Some(vec![Message {
        role: Role::User,
        content,
    }]);
    (run.convo, run.reply, run.file, run.busy, run.error, run.branch_ask) =
        (Vec::new(), None, file, false, None, None);
    run.draft.clear();
}
