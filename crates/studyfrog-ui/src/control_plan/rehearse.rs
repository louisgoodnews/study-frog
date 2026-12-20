//! The clicks `rehearse ...` stands for: setup, start, the reveal, ratings, marks and the typed or
//! chosen answer (STORY-0222). Pure: the state gives the messages a user's clicks would send.

use studyfrog_rehearsal::input::Action;

use crate::control_cmd::RehearseCmd;
use crate::control_exam::on_case;
use crate::control_plan::Plan;
use crate::msg::{Msg, MsgRehearsal, MsgVault};
use crate::run_update::choice::{ChoiceMsg, check_choose, is_pending};
use crate::setup::case::CaseMsg;
use crate::state::{Screen, State};

/// Checks a rehearsal command against the exam rules, then turns it into the messages that drive the rehearsal screen.
pub fn plan(state: &State, cmd: &RehearseCmd) -> Result<Plan, String> {
    crate::control_exam::check(state, cmd)?;
    let act = |a| vec![vec![Msg::Rehearsal(MsgRehearsal::RunAction(a))]];
    Ok(match cmd {
        RehearseCmd::Setup(args) => vec![crate::control_setup::setup_msgs(state, args)?],
        RehearseCmd::Start => vec![vec![
            Msg::Vault(MsgVault::Navigate(Screen::Rehearse)),
            Msg::Rehearsal(MsgRehearsal::StartRunClicked),
        ]],
        RehearseCmd::Flip => act(Action::Flip),
        RehearseCmd::Answer(text) => vec![vec![
            Msg::Rehearsal(MsgRehearsal::AnswerEdited(text.clone())),
            Msg::Rehearsal(MsgRehearsal::RunAction(Action::SubmitAnswer(text.clone()))),
        ]],
        RehearseCmd::Rate(r) => act(Action::Rate(*r)),
        RehearseCmd::Mark(d) => act(Action::Mark(*d)),
        RehearseCmd::Skip => act(Action::Skip),
        RehearseCmd::Convert(to) => act(Action::Convert(*to)),
        RehearseCmd::Hint => act(Action::OpenHint),
        RehearseCmd::Pause => act(Action::Pause),
        RehearseCmd::Resume => act(Action::Resume),
        RehearseCmd::Stop => act(Action::Abort),
        RehearseCmd::Speech(cmd) => crate::control_cmd::speech::plan(state, cmd)?,
        RehearseCmd::Leave | RehearseCmd::Finish => {
            vec![vec![Msg::Rehearsal(MsgRehearsal::LeaveRun)]]
        }
        RehearseCmd::Type(text) => vec![vec![Msg::Rehearsal(MsgRehearsal::AnswerEdited(
            text.clone(),
        ))]],
        RehearseCmd::Choose(numbers) => match on_case(state) {
            Some(len) => vec![case_pick_msgs(numbers, len)?],
            None => {
                let indices = check_choose(state, numbers)?;
                vec![vec![Msg::Rehearsal(MsgRehearsal::Choice(ChoiceMsg::Set(
                    indices,
                )))]]
            }
        },
        RehearseCmd::Submit if is_pending(state) => {
            vec![vec![Msg::Rehearsal(MsgRehearsal::Choice(
                ChoiceMsg::Submit,
            ))]]
        }
        RehearseCmd::Submit => {
            // The same text the on-screen Submit sends: a case in an exam locks its choice too.
            let text = state
                .rehearse
                .run
                .as_ref()
                .map(crate::setup::case::run::exam_choice::submit_text)
                .unwrap_or_default();
            act(Action::SubmitAnswer(text))
        }
    })
}

/// The messages that tick exactly the options with these 1-based numbers on a case of `len` options.
fn case_pick_msgs(chosen: &[usize], len: usize) -> Result<Vec<Msg>, String> {
    if let Some(n) = chosen.iter().find(|&&n| n == 0 || n > len) {
        return Err(format!("option {n} is not one of the {len}"));
    }
    Ok((0..len)
        .map(|i| Msg::Case(CaseMsg::RunPick(i, chosen.contains(&(i + 1)))))
        .collect())
}

#[cfg(test)]
mod tests;
