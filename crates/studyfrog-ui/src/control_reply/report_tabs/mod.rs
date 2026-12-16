//! The figures each reports tab shows, as JSON. Pure: one function per tab, each reading only what
//! the tab draws.

mod activity;
mod habits;
mod recall;

use serde_json::Value;
use studyfrog_service::reports::ReportBundle;

use crate::explorer_ui::ReportTab;
use crate::state::State;

/// Rows of a list (leeches, runs) a tab answers with at most.
const MAX_LIST: usize = 20;

/// The figures of one tab.
pub fn figures(state: &State, r: &ReportBundle, tab: ReportTab) -> Value {
    match tab {
        ReportTab::Performance => activity::performance(state),
        ReportTab::Memory => recall::memory(r),
        ReportTab::Familiarity => recall::familiarity(r),
        ReportTab::Calibration => recall::calibration(r),
        ReportTab::Cognitive => recall::cognitive(r),
        ReportTab::Runs => activity::runs(r),
        ReportTab::Habits => habits::habits(r),
        ReportTab::Leeches => habits::leeches(r),
        ReportTab::Workload => habits::workload(state, r),
        ReportTab::Bio => activity::bio(state),
    }
}
