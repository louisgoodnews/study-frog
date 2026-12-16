//! The page of a stack: its tabs (the last one is remembered per stack), the Summary read when its tab opens, and the status
//! chip of the header. Pure.

pub mod format_switch;
pub mod presentation;

/// Applying stack-view messages to the state.
mod apply;
mod moves;
mod reads;

use apply::apply;
use moves::stack_moved;
pub use reads::{sync, sync_data};

use crate::effect::{Effect, EffectVault};

use studyfrog_core::{status::Status, uid::Uid};
use studyfrog_service::stack_summary::StackSummary;

pub use crate::stack_goals::Goals;
pub(crate) use crate::stack_tabs::TABS;
use crate::stack_tabs::remembered;
pub use crate::stack_tabs::{StackTab, tab_of};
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

/// The folder of the stack on screen, when the library is showing a stack.
pub(crate) fn open_folder(state: &State) -> Option<&str> {
    match &state.browser.selection {
        Selection::Stack(f) if state.screen == Screen::Library => Some(f),
        _ => None,
    }
}

/// Remember the tab shown for the open stack, and the effect that saves it.
fn select(state: &mut State, tab: StackTab) -> Vec<Effect> {
    let Some(folder) = open_folder(state).map(str::to_owned) else {
        return Vec::new();
    };
    let app = remembered(&state.app, &folder, tab);
    let effects = vec![Effect::Vault(EffectVault::SaveAppSettings(app.clone()))];
    state.app = app;
    effects
}

/// Show `text` as the notice of the given kind.
fn notice(state: &mut State, kind: NoticeKind, text: String) {
    state.notice = Some(Notice { kind, text });
}

/// Handle a message of the stack page. The goals and the presentation steps call other modules by
/// value and stay here; every other message is applied in place by [`apply`].
pub fn update(state: &mut State, msg: StackViewMsg) -> Vec<Effect> {
    match msg {
        StackViewMsg::GoalsSave => crate::stack_goals::save_goals(state),
        StackViewMsg::GoalsSaved(result) => crate::stack_goals::goals_saved(state, result),
        StackViewMsg::Presentation(m) => presentation::update(state, m),
        StackViewMsg::FormatSwitch(m) => format_switch::update(state, m),
        other => apply(state, other),
    }
}
