//! The steps of a prompt run that work with the import: importing the answer's CSV, showing it and sending its problems back.

use studyfrog_agent::provider::{Message, Role};
use studyfrog_service::prompts::{csv_of_reply, problem_of_reply};
use studyfrog_service::xfer_adapters::CSV_LAYOUT;
use studyfrog_service::xfer_csv_map::ai_message;

use super::flow::failed;
use crate::effect::Effect;
use crate::prompts_ui::PromptsEffect;
use crate::state::State;
use crate::transfer_ui::{Tab, TransferMsg};

/// Whether the answer is questions to the learner: no CSV block and no problem.
pub fn is_question(reply: &str) -> bool {
    csv_of_reply(reply).is_none() && problem_of_reply(reply).is_none()
}

/// Start the import of the CSV block in the answer, or say why there is none.
pub(super) fn import_reply(state: &mut State) -> Vec<Effect> {
    let reply = state.prompt_run.reply.clone().unwrap_or_default();
    match (csv_of_reply(&reply), problem_of_reply(&reply)) {
        (Some(csv), _) => vec![Effect::Prompts(PromptsEffect::WriteReply(csv))],
        (None, Some(why)) => {
            failed(state, format!("The assistant could not do it: {why}"));
            Vec::new()
        }
        (None, None) => {
            failed(state, "The answer holds no CSV block to import.");
            Vec::new()
        }
    }
}

/// Open the import tab on the written CSV file and preview it.
pub(super) fn open_import(state: &mut State, path: String) -> Vec<Effect> {
    let steps = [
        TransferMsg::Open(Tab::Import, None),
        TransferMsg::Path(path),
        TransferMsg::Preview,
    ];
    let mut all = Vec::new();
    for step in steps {
        all.extend(crate::transfer_ui::update(state, step));
    }
    all
}

/// Prepare the import preview's problems to be sent back to the assistant, after Send.
pub(super) fn ask_to_fix(state: &mut State) -> Vec<Effect> {
    let problems = state
        .transfer
        .preview
        .as_ref()
        .and_then(|p| p.csv.as_ref())
        .map(|c| c.problems.clone())
        .unwrap_or_default();
    if problems.is_empty() || state.prompt_run.convo.is_empty() {
        failed(state, "There is nothing to send back.");
        return Vec::new();
    }
    let mut messages = state.prompt_run.convo.clone();
    messages.push(Message {
        role: Role::User,
        content: ai_message(CSV_LAYOUT, &problems),
    });
    state.prompt_run.outgoing = Some(messages);
    state.prompt_run.error = None;
    state.modal = None;
    crate::nav::navigate_in_place(state, crate::state::Screen::Agent)
}
