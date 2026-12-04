//! The page of a stack: its tabs (the last one is remembered per stack), the Summary read when its tab opens, and the status
//! chip of the header. Pure.
pub mod format_switch;
pub mod presentation;
use crate::effect::{Effect, EffectPlanner, EffectReports, EffectVault};

use studyfrog_core::{status::Status, uid::Uid};
use studyfrog_service::stack_summary::StackSummary;

use crate::library_bulk::LibraryEffect;
pub use crate::stack_goals::{Goals, sync_goals};
use crate::stack_tabs::remembered;
pub use crate::stack_tabs::{StackTab, TABS, tab_label, tab_of};
use crate::state::{Notice, NoticeKind, Screen, Selection, State, VaultInfo};

/// The summary read for one stack, and whether one is being read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StackViewState {
    /// The folder, the library generation it was read at, and the summary.
    pub summary: Option<(String, u64, Box<StackSummary>)>,
    /// The folder and generation being read.
    pub loading: Option<(String, u64)>,
    /// The goals of the open stack: its folder, what is saved and what is typed.
    pub goals: Option<Goals>,
    /// How the roadmap is zoomed.
    pub zoom: crate::stack_roadmap::Zoom,
    /// The stack and tab whose extra data was asked for.
    pub asked: Option<(String, StackTab)>,
}

/// What happened on the stack page.
#[derive(Debug, Clone, PartialEq)]
pub enum StackViewMsg {
    /// Show a tab of the open stack.
    Select(StackTab),
    /// The next (`1`) or previous (`-1`) tab.
    Step(i32),
    /// The summary of a stack arrived.
    Loaded(String, u64, Result<Box<StackSummary>, String>),
    /// The goals of a stack were read.
    GoalsLoaded(String, Result<String, String>),
    /// The goals text was edited.
    GoalsEdited(String),
    /// Write the goals to the stack's file.
    GoalsSave,
    /// The goals were written.
    GoalsSaved(Result<Box<VaultInfo>, String>),
    /// Zoom the roadmap.
    Zoom(crate::stack_roadmap::Zoom),
    /// Give the stack a status (`None`: automatic).
    SetStatus(Uid, Option<Status>),
    /// The status was written.
    StatusSet(Result<Box<VaultInfo>, String>),
    /// The presentation menu of a deck (see `presentation`).
    Presentation(presentation::PresentationMsg),
    /// The format-comparison switch of a deck (see `format_switch`).
    FormatSwitch(format_switch::FormatMsg),
    /// Move a stack (`src`) into `dst_folder` (`""` for standalone top-level).
    MoveStack(String, String),
    /// The stack was moved (`(info, old_folder, new_folder)`).
    Moved(Result<Box<(VaultInfo, String, String)>, String>),
}

pub(crate) fn open_folder(state: &State) -> Option<&str> {
    match &state.browser.selection {
        Selection::Stack(f) if state.screen == Screen::Library => Some(f),
        _ => None,
    }
}

fn select(state: &mut State, tab: StackTab) -> Vec<Effect> {
    let Some(folder) = open_folder(state).map(str::to_owned) else {
        return Vec::new();
    };
    let app = remembered(&state.app, &folder, tab);
    let effects = vec![Effect::Vault(EffectVault::SaveAppSettings(app.clone()))];
    state.app = app;
    effects
}

fn notice(state: &mut State, kind: NoticeKind, text: String) {
    state.notice = Some(Notice { kind, text });
}

/// Handle a message of the stack page. The goals and the presentation steps call other modules by
/// value and stay here; every other message is applied in place by [`apply`].
pub fn update(state: State, msg: StackViewMsg) -> (State, Vec<Effect>) {
    match msg {
        StackViewMsg::GoalsSave => crate::stack_goals::save_goals(state),
        StackViewMsg::GoalsSaved(result) => crate::stack_goals::goals_saved(state, result),
        StackViewMsg::Presentation(m) => presentation::update(state, m),
        StackViewMsg::FormatSwitch(m) => format_switch::update(state, m),
        other => {
            let mut state = state;
            let fx = apply(&mut state, other);
            (state, fx)
        }
    }
}

/// Applies a message of the stack page to the state and returns its effects.
fn apply(state: &mut State, msg: StackViewMsg) -> Vec<Effect> {
    match msg {
        StackViewMsg::Select(tab) => select(state, tab),
        StackViewMsg::Step(by) => {
            let at = open_folder(state).map_or(0, |f| {
                TABS.iter()
                    .position(|(t, _, _)| *t == tab_of(&state.app, f))
                    .unwrap_or(0)
            });
            let next = (at as i32 + by).rem_euclid(TABS.len() as i32) as usize;
            select(state, TABS[next].0)
        }
        StackViewMsg::Loaded(folder, generation, Ok(summary)) => {
            state.library.stack_view.loading = None;
            state.library.stack_view.summary = Some((folder, generation, summary));
            Vec::new()
        }
        StackViewMsg::Loaded(_, _, Err(e)) => {
            state.library.stack_view.loading = None;
            notice(
                state,
                NoticeKind::Error,
                format!("Could not read the summary: {e}"),
            );
            Vec::new()
        }
        StackViewMsg::GoalsLoaded(folder, Ok(text)) => {
            let goals = Goals {
                folder,
                saved: text.clone(),
                draft: text,
                saving: false,
            };
            state.library.stack_view.goals = Some(goals);
            Vec::new()
        }
        StackViewMsg::GoalsLoaded(_, Err(e)) => {
            notice(
                state,
                NoticeKind::Error,
                format!("Could not read the goals: {e}"),
            );
            Vec::new()
        }
        StackViewMsg::GoalsEdited(text) => {
            if let Some(g) = &mut state.library.stack_view.goals {
                g.draft = text;
            }
            Vec::new()
        }
        StackViewMsg::Zoom(zoom) => {
            state.library.stack_view.zoom = zoom;
            Vec::new()
        }
        StackViewMsg::SetStatus(uid, status) => {
            vec![Effect::Library(LibraryEffect::SetStatus(uid, status))]
        }
        StackViewMsg::StatusSet(Ok(info)) => {
            state.vault = Some(*info);
            state.library.stale = true;
            crate::browse::reload(&state.browser.selection)
        }
        StackViewMsg::StatusSet(Err(e)) => {
            notice(
                state,
                NoticeKind::Error,
                format!("Could not set the status: {e}"),
            );
            Vec::new()
        }
        StackViewMsg::MoveStack(src, dst) => {
            vec![Effect::Library(LibraryEffect::MoveStack(src, dst))]
        }
        StackViewMsg::Moved(result) => stack_moved(state, result),
        StackViewMsg::GoalsSave | StackViewMsg::GoalsSaved(_) => Vec::new(), // handled by update
        StackViewMsg::Presentation(_) | StackViewMsg::FormatSwitch(_) => Vec::new(), // handled by update
    }
}

fn stack_moved(
    state: &mut State,
    result: Result<Box<(VaultInfo, String, String)>, String>,
) -> Vec<Effect> {
    match result {
        Ok(boxed) => {
            let (info, src, dst) = *boxed;
            state.vault = Some(info);
            state.library.stale = true;
            if let Selection::Stack(f) = &mut state.browser.selection {
                if *f == src {
                    *f = dst.clone();
                } else if let Some(rest) = f.strip_prefix(&format!("{src}/")) {
                    *f = format!("{dst}/{rest}");
                }
            }
            if let Some(e) = &mut state.editor
                && let Some(rest) = e.path.strip_prefix(&format!("{src}/"))
            {
                e.path = format!("{dst}/{rest}");
            }
            crate::browse::reload(&state.browser.selection)
        }
        Err(e) => {
            notice(
                state,
                NoticeKind::Error,
                format!("Could not move the stack: {e}"),
            );
            Vec::new()
        }
    }
}

/// Read the summary when the Summary tab of a stack is on screen and what is held is for another stack or an older list.
pub fn sync(state: &mut State) -> Vec<Effect> {
    let generation = state.library.generation;
    let Some(folder) = open_folder(state).map(str::to_owned) else {
        return Vec::new();
    };
    let held = state
        .library
        .stack_view
        .summary
        .as_ref()
        .is_some_and(|(f, g, _)| *f == folder && *g == generation);
    let asked = state
        .library
        .stack_view
        .loading
        .as_ref()
        .is_some_and(|(f, g)| *f == folder && *g == generation);
    let wants = matches!(
        tab_of(&state.app, &folder),
        StackTab::Summary | StackTab::Substacks
    );
    if !wants || held || asked || state.library.stale {
        return Vec::new();
    }
    state.library.stack_view.loading = Some((folder.clone(), generation));
    let effect = Effect::Library(LibraryEffect::LoadSummary(folder, generation));
    vec![effect]
}

/// Read what a tab needs that is not read anywhere else: the sessions for the Calendar, the reports for Reports
/// and for the exam pacer on Summary.
pub fn sync_data(state: &mut State) -> Vec<Effect> {
    let Some(folder) = open_folder(state).map(str::to_owned) else {
        return Vec::new();
    };
    let tab = tab_of(&state.app, &folder);
    let effects = match tab {
        StackTab::Calendar if !state.planner.loaded => {
            vec![Effect::Planner(EffectPlanner::LoadSessions)]
        }
        StackTab::Reports | StackTab::Summary if state.reports.is_none() => {
            vec![Effect::Reports(EffectReports::BuildReports)]
        }
        _ => Vec::new(),
    };
    if effects.is_empty() || state.library.stack_view.asked == Some((folder.clone(), tab)) {
        return Vec::new();
    }
    state.library.stack_view.asked = Some((folder, tab));
    effects
}
