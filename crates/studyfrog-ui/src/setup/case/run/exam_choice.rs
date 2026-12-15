//! The exam's choice of a case study (BUG-0071): the ticked options and the justification are locked as the
//! answer, and the choice is graded by the same rule as answer mode (`score_case`). Other items keep the typed
//! answer. Notes stay out of exams. Pure.

use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::case_study::CaseStudyItem;
use studyfrog_rehearsal::session::current_item;
use studyfrog_service::compare::Scored;

use super::{picked_options, score_case};
use crate::effect::Effect;
use crate::exam_ui::is_exam;
use crate::msg::Msg;
use crate::run_state::{AnswerEffect, RunView};
use crate::setup::case::CaseMsg;
use crate::state::State;

/// The case study on screen, when the item is one.
pub fn case_of(run: &RunView) -> Option<&CaseStudyItem> {
    current_item(&run.session)
        .and_then(|uid| run.content.get(&uid))
        .and_then(|c| c.case.as_deref())
}

/// The answer an exam locks for the item on screen. A case in an exam is its ticked options ("Choice: ...")
/// and the justification after them; other items lock the typed answer. Empty when nothing is ready.
pub fn submit_text(run: &RunView) -> String {
    let Some(case) = case_of(run).filter(|_| is_exam(run)) else {
        return run.answer.clone();
    };
    let picked = picked_options(case, &run.case_run.picks);
    if picked.is_empty() {
        return String::new();
    }
    let mut text = format!("Choice: {}", picked.join(", "));
    if !run.answer.trim().is_empty() {
        text.push('\n');
        text.push_str(run.answer.trim());
    }
    text
}

/// The score an exam gives a case when its answer is submitted: the choice rule of answer mode. None for
/// other items and other runs.
pub fn exam_choice_score(run: &RunView) -> Option<(Uid, Scored)> {
    let uid = current_item(&run.session)?;
    let case = case_of(run).filter(|_| is_exam(run))?;
    Some((uid, score_case(case, &run.case_run.picks, &run.answer).0))
}

/// Store the choice score of an exam's case on the run, and the effect that records it as the item's score.
pub fn record_choice(run: &mut RunView, item: Uid, scored: Scored) -> Effect {
    run.scores.insert(item, scored.clone());
    Effect::Answer(AnswerEffect::Record {
        run: run.session.run.uid,
        item,
        scored: Box::new(scored),
    })
}

/// The messages that set the options of the case on screen to exactly `chosen` (1-based, as the control
/// protocol numbers them). Errors when the item is not a case or a number is not an option.
pub fn pick_msgs(state: &State, chosen: &[usize]) -> Result<Vec<Msg>, String> {
    let run = state.rehearse.run.as_ref().ok_or("there is no run")?;
    let case = case_of(run).ok_or("this item is not a case study: there is no choice to make")?;
    let n = case.options.len();
    if let Some(bad) = chosen.iter().find(|c| **c == 0 || **c > n) {
        return Err(format!(
            "choice {bad} is not an option: the options are 1 to {n}"
        ));
    }
    Ok((0..n)
        .map(|i| Msg::Case(CaseMsg::RunPick(i, chosen.contains(&(i + 1)))))
        .collect())
}
