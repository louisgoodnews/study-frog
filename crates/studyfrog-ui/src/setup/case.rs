//! Case-study rehearsal on the rehearse screen (STORY-0181): the case on screen, the choice and the
//! justification, and the evaluation. The keyword check runs at once; a local model, when one is
//! selected, checks the justification too and replaces that result when it answers. The rules are in
//! `studyfrog-rehearsal::case_study`, the scoring in `studyfrog-agent::rubric_eval`. Pure.
use crate::effect::EffectBrowse;

use studyfrog_agent::rubric_eval::EvalReport;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::case_study::CaseStudyItem;

mod check;
pub mod run;

use crate::effect::Effect;
use crate::setup::stack_source::{StackSource, stack_source};
use crate::state::State;

/// Moving the case-study setup to its next step.
mod next;
use next::next;

/// Messages of the case-study view.
#[derive(Debug, Clone, PartialEq)]
pub enum CaseMsg {
    /// Open the case studies of the stack that is selected.
    Open,
    /// The case studies read, or why they could not be.
    Loaded(Result<Vec<(Uid, CaseStudyItem)>, String>),
    /// An option was ticked (or unticked): its index and the new value.
    Pick(usize, bool),
    /// The justification was edited.
    Rationale(String),
    /// Check the answer.
    Submit,
    /// The local model answered (its reply text, or why there was none).
    ModelReplied(Result<String, String>),
    /// An option of the case in a run was ticked (or unticked).
    RunPick(usize, bool),
    /// Check the answer of the case in a run.
    RunCheck,
    /// The case's score was stored, or why not.
    Recorded(Result<(), String>),
    /// The next case.
    Next,
    /// Close the case-study view.
    Close,
}

/// The case-study view: the cases of a stack and the answer given to the current one.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CaseUi {
    /// The valid case studies of the stack.
    pub cases: Vec<(Uid, CaseStudyItem)>,
    /// The case on screen.
    pub current: usize,
    /// Which options are ticked, one per option of the current case.
    pub picked: Vec<bool>,
    /// The justification being written.
    pub rationale: String,
    /// The evaluation of the answer, once it is checked.
    pub report: Option<EvalReport>,
    /// The local model is checking the justification.
    pub pending: bool,
    /// The report came from the local model (otherwise from the keyword check).
    pub checked_by_model: bool,
    /// Why the local model did not check it, when it was asked and could not.
    pub note: Option<String>,
    /// The cases are being read.
    pub loading: bool,
    /// Why there is nothing to show.
    pub error: Option<String>,
}

/// Handle a case-study message. Opening, checking and the run's answers call their own modules by value; the rest
/// are applied in place by [`apply`].
pub fn update(state: State, msg: CaseMsg) -> (State, Vec<Effect>) {
    match msg {
        CaseMsg::Open => open_step(state),
        CaseMsg::Submit => submit_step(state),
        CaseMsg::RunPick(i, on) => (run::pick(state, i, on), Vec::new()),
        CaseMsg::RunCheck => run::check(state),
        m => {
            let mut state = state;
            let fx = apply(&mut state, m);
            (state, fx)
        }
    }
}

/// Replaces the open case view with `f` of it. Does nothing when no case view is open.
fn edit(state: &mut State, f: impl FnOnce(CaseUi) -> CaseUi) {
    if let Some(cs) = state.rehearse.case_study.take() {
        state.rehearse.case_study = Some(f(cs));
    }
}

/// Opening the case studies, applied in place and handed back by value to [`update`].
fn open_step(state: State) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = open(&mut state);
    (state, fx)
}

/// Checking the answer, applied in place and handed back by value to [`update`].
fn submit_step(state: State) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = check::submit(&mut state);
    (state, fx)
}

/// Applies one case-study message to the state in place and returns its effects.
fn apply(state: &mut State, msg: CaseMsg) -> Vec<Effect> {
    match msg {
        CaseMsg::Loaded(result) => edit(state, |cs| loaded(cs, result)),
        CaseMsg::Pick(i, on) => edit(state, |cs| pick(cs, i, on)),
        CaseMsg::Rationale(text) => edit(state, |cs| CaseUi {
            rationale: text,
            ..cs
        }),
        CaseMsg::ModelReplied(result) => edit(state, |cs| check::model_replied(cs, result)),
        CaseMsg::Next => edit(state, next),
        CaseMsg::Recorded(result) => recorded(state, result),
        CaseMsg::Close => state.rehearse.case_study = None,
        _ => {}
    }
    Vec::new()
}

/// The options ticked in the current case, by name.
pub fn picked_names(cs: &CaseUi) -> Vec<String> {
    let Some((_, case)) = cs.cases.get(cs.current) else {
        return Vec::new();
    };
    case.options
        .iter()
        .zip(&cs.picked)
        .filter(|(_, on)| **on)
        .map(|(o, _)| o.clone())
        .collect()
}

/// Sets the open case view (`None` closes it).
pub(super) fn with_case(state: &mut State, case: Option<CaseUi>) {
    state.rehearse.case_study = case;
}

fn open(state: &mut State) -> Vec<Effect> {
    let folder = match stack_source(state) {
        StackSource::Stack(f) => Some(f),
        StackSource::Inbox => None,
        StackSource::Nothing => {
            let cs = CaseUi {
                error: Some(
                    "Tick a stack in the What step, or open one in the library, then its case studies."
                        .to_owned(),
                ),
                ..CaseUi::default()
            };
            with_case(state, Some(cs));
            return Vec::new();
        }
    };
    let cs = CaseUi {
        loading: true,
        ..CaseUi::default()
    };
    with_case(state, Some(cs));
    vec![Effect::Browse(EffectBrowse::LoadCases(folder))]
}

fn loaded(cs: CaseUi, result: Result<Vec<(Uid, CaseStudyItem)>, String>) -> CaseUi {
    match result {
        Err(e) => CaseUi {
            loading: false,
            error: Some(e),
            ..cs
        },
        Ok(cases) if cases.is_empty() => CaseUi {
            loading: false,
            error: Some("This stack has no case studies yet.".to_owned()),
            ..cs
        },
        Ok(cases) => {
            let picked = vec![false; options_of(&cases, 0)];
            CaseUi {
                cases,
                loading: false,
                error: None,
                picked,
                ..cs
            }
        }
    }
}

fn options_of(cases: &[(Uid, CaseStudyItem)], idx: usize) -> usize {
    cases.get(idx).map_or(0, |(_, c)| c.options.len())
}

fn pick(cs: CaseUi, i: usize, on: bool) -> CaseUi {
    let mut cs = cs;
    if let Some(slot) = cs.picked.get_mut(i) {
        *slot = on;
    }
    cs
}

/// Say when a case's score could not be stored; a stored score needs no word.
fn recorded(state: &mut State, result: Result<(), String>) {
    if let Err(e) = result {
        state.notice = Some(crate::state::Notice {
            kind: crate::state::NoticeKind::Error,
            text: format!("The case's score was not saved: {e}"),
        });
    }
}
