//! The home screen's update logic and the shortcuts that start a rehearsal from it. Pure.
use crate::msg::MsgRehearsal;

use studyfrog_service::home::HomeSummary;

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::msg::Msg;
use crate::nav::navigate_in_place;
use crate::run_update;
use crate::setup::{Preset, Rehearse, SetupEdit, SetupStep, apply_edit, form_for_preset};
use crate::state::{Notice, NoticeKind, Screen, State};

/// Messages of the home screen.
#[derive(Debug, Clone, PartialEq)]
pub enum HomeMsg {
    /// The summary was read.
    Loaded(Result<Box<HomeSummary>, String>),
    /// Start today's spaced run right away.
    StartToday,
    /// Open the run setup for one stack (and the stacks inside it).
    RehearseStack(String),
}

/// Keep the summary; a failure is reported and the last numbers stay.
fn loaded(state: &mut State, result: Result<Box<HomeSummary>, String>) -> Vec<Effect> {
    match result {
        Ok(h) => state.home = Some(*h),
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: label_args(&state.lang, "home-load-failed", &[("error", &e)]),
            });
        }
    }
    Vec::new()
}

/// Sets the rehearsal form to the spaced preset, opens the rehearse screen and starts the run.
fn start_today(state: &mut State) -> Vec<Effect> {
    let form = form_for_preset(Preset::Spaced, state.rehearse.form.mode);
    *state.rehearse = Rehearse {
        form,
        run: None,
        ..(*state.rehearse).clone()
    };
    state.screen = Screen::Rehearse;
    run_update::update(state, Msg::Rehearsal(MsgRehearsal::StartRunClicked))
}

/// Sets up a rehearsal of the stack at the folder and of its subfolders, opens the rehearse screen and refreshes its preview.
fn rehearse_stack(state: &mut State, folder: &str) -> Vec<Effect> {
    let uids: Vec<_> = state
        .vault
        .iter()
        .flat_map(|v| v.overview.stacks.iter())
        .filter(|s| s.folder == folder || s.folder.starts_with(&format!("{folder}/")))
        .map(|s| s.uid)
        .collect();
    let form = apply_edit(
        form_for_preset(Preset::Spaced, state.rehearse.form.mode),
        SetupEdit::Stacks(uids, true),
    );
    *state.rehearse = Rehearse {
        form,
        run: None,
        step: SetupStep::How,
        ..(*state.rehearse).clone()
    };
    navigate_in_place(state, Screen::Rehearse);
    crate::setup::refresh_preview_in_place(state)
}

/// Handle the home screen's messages.
pub fn update(state: &mut State, msg: HomeMsg) -> Vec<Effect> {
    match msg {
        HomeMsg::Loaded(result) => loaded(state, result),
        HomeMsg::StartToday => start_today(state),
        HomeMsg::RehearseStack(folder) => rehearse_stack(state, &folder),
    }
}
