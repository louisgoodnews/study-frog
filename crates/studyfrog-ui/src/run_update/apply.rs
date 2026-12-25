//! The run messages applied to the state in place (STORY-0222 and the rehearsal run screen). Each arm changes
//! the state and returns its effects; nothing takes the whole state by value.
use studyfrog_core::run::RunMode;

use crate::effect::{Effect, EffectRehearsal};
use crate::model::ui_language::label_args;
use crate::msg::Msg;
use crate::msg::MsgRehearsal;
use crate::msg::rehearsal::StartedRun;
use crate::run_results::{answer_scored, rerated};
use crate::run_state::{ItemContent, RunView};
use crate::state::{Notice, NoticeKind, Screen, State};

use super::engine::{act_in_place, begin_run_in_place};
use super::is_over;

/// Shows `text` as an error notice.
pub(crate) fn set_error(state: &mut State, text: impl Into<String>) {
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text: text.into(),
    });
}

/// Apply one run message to the state in place and return its effects.
pub(crate) fn apply(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Rehearsal(MsgRehearsal::StartRunClicked) => start_clicked(state),
        Msg::Rehearsal(MsgRehearsal::RunReady(result)) => run_ready(state, result),
        Msg::Rehearsal(MsgRehearsal::RunAction(action)) => act_in_place(state, action),
        Msg::Rehearsal(MsgRehearsal::AnswerEdited(text)) => {
            with_run(state, |r| RunView { answer: text, ..r });
            Vec::new()
        }
        Msg::Rehearsal(MsgRehearsal::ItemLoaded(uid, result)) => item_loaded(state, uid, result),
        Msg::Rehearsal(MsgRehearsal::AnswerScored(uid, result)) => {
            answer_scored(state, uid, result)
        }
        Msg::Rehearsal(MsgRehearsal::ApplySuggestion { item, expected, to }) => {
            vec![Effect::Rehearsal(EffectRehearsal::Rerate {
                item,
                expected,
                to,
            })]
        }
        Msg::Rehearsal(MsgRehearsal::Rerated(uid, result)) => rerated(state, uid, result),
        Msg::Rehearsal(MsgRehearsal::StepRecorded(Err(e))) => {
            let text = label_args(
                &state.lang,
                "ui-misc-run-save-step-failed",
                &[("error", &e)],
            );
            set_error(state, text);
            Vec::new()
        }
        Msg::Rehearsal(MsgRehearsal::LeaveRun) => leave(state),
        _ => Vec::new(),
    }
}

/// Replaces the run's view with `f` of it, when a run is on screen.
fn with_run(state: &mut State, f: impl FnOnce(RunView) -> RunView) {
    state.rehearse.run = state.rehearse.run.take().map(f);
}

/// The start button: a match run starts from its screen, any other run is planned and started by the caller.
fn start_clicked(state: &mut State) -> Vec<Effect> {
    if state.rehearse.starting || state.rehearse.run.is_some() {
        return Vec::new();
    }
    if state.rehearse.form.mode == RunMode::Match {
        state.screen = Screen::Match;
        return crate::match_ui::request_load(state);
    }
    let form = &state.rehearse.form;
    match crate::setup::plan_from_form(form, 0) {
        Ok(plan) => {
            let effect = Effect::Rehearsal(EffectRehearsal::StartRun {
                plan,
                mode: form.mode,
            });
            state.rehearse.starting = true;
            state.notice = None;
            vec![effect]
        }
        Err(reason) => {
            set_error(state, reason);
            Vec::new()
        }
    }
}

/// The start request answered: the run begins, or the error is shown.
fn run_ready(state: &mut State, result: Result<StartedRun, String>) -> Vec<Effect> {
    state.rehearse.starting = false;
    match result {
        Ok(started) => begin_run_in_place(state, started, None),
        Err(e) => {
            let text = label_args(&state.lang, "ui-misc-run-start-failed", &[("error", &e)]);
            set_error(state, text);
            Vec::new()
        }
    }
}

/// An item's content arrived: it is stored for the run, and its choice block is noted.
fn item_loaded(
    state: &mut State,
    uid: studyfrog_core::uid::Uid,
    result: Result<ItemContent, String>,
) -> Vec<Effect> {
    let content = match result {
        Ok(c) => c,
        Err(e) => {
            let text = label_args(
                &state.lang,
                "ui-misc-run-load-item-failed",
                &[("error", &e)],
            );
            let prompt = label_args(&state.lang, "ui-misc-run-item-unloaded", &[("error", &e)]);
            set_error(state, text);
            ItemContent {
                title: String::new(),
                prompt,
                ..Default::default()
            }
        }
    };
    if let Some(run) = &mut state.rehearse.run {
        run.blocks
            .insert(uid, crate::run_state::blocks_of(&content));
        super::choice::note_item(run, uid, &content);
        run.content.insert(uid, content);
    }
    Vec::new()
}

/// Leaves a finished run and shows the setup preview again; a run still going is kept.
fn leave(state: &mut State) -> Vec<Effect> {
    match &state.rehearse.run {
        Some(run) if is_over(run) => {
            state.rehearse.run = None;
            crate::setup::refresh_preview_in_place(state)
        }
        _ => Vec::new(),
    }
}
