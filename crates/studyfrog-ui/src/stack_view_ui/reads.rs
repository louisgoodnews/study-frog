//! The reads a stack tab needs: its summary for the Summary and Substacks tabs, and the sessions and reports of the others.

use crate::effect::{Effect, EffectPlanner, EffectReports};
use crate::library_bulk::LibraryEffect;
use crate::state::State;

use super::{StackTab, open_folder, tab_of};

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
