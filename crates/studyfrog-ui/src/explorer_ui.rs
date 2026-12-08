//! The performance explorer on the reports screen: what is shown and how it changes. Pure.
use crate::effect::EffectReports;

use studyfrog_service::explore::{Explorer, Period, Scope};

use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, State};

/// The two halves of the reports screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReportTab {
    /// How the user did, by vault, stack and item.
    #[default]
    Performance,
    /// Retention, answer times and the forecast.
    Memory,
    /// How familiar the user is with the items.
    Familiarity,
    /// Self-assessment calibration against measured performance.
    Calibration,
    /// Timing, weekly recall, velocity and calibration from the review history.
    Cognitive,
    /// The history of runs.
    Runs,
    /// Recall by hour and weekday, and fatigue within a run.
    Habits,
    /// Items that keep failing and pairs that interfere.
    Leeches,
    /// The simulated workload ahead and the exam pacers.
    Workload,
    /// Bio recording timeline, 24h summary, and recall correlations (`EPIC-078`).
    Bio,
}

/// The tabs by the word that names them on the command line (`--screen reports:<word>`).
pub const TAB_WORDS: [(&str, ReportTab); 10] = [
    ("performance", ReportTab::Performance),
    ("memory", ReportTab::Memory),
    ("familiarity", ReportTab::Familiarity),
    ("calibration", ReportTab::Calibration),
    ("cognitive", ReportTab::Cognitive),
    ("runs", ReportTab::Runs),
    ("habits", ReportTab::Habits),
    ("leeches", ReportTab::Leeches),
    ("workload", ReportTab::Workload),
    ("bio", ReportTab::Bio),
];

/// The tab a word names.
pub fn tab_named(word: &str) -> Option<ReportTab> {
    TAB_WORDS.iter().find(|(w, _)| *w == word).map(|(_, t)| *t)
}

/// What the explorer is looking at and what it found.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ExplorerState {
    /// The tab on screen.
    pub tab: ReportTab,
    /// What is being looked at.
    pub scope: Scope,
    /// How far back.
    pub period: Period,
    /// The latest numbers for the scope and period.
    pub data: Option<Box<Explorer>>,
    /// Only runs of this mode in the history of runs.
    pub mode: Option<studyfrog_core::run::RunMode>,
    /// Reviews an hour or weekday needs before it can be a peak or trough (0: the report's default).
    pub min_bucket: u32,
    /// Days the workload shows: 30, 90 or 365 (0: 30).
    pub horizon: u16,
    /// Show the workload in study minutes instead of reviews.
    pub minutes: bool,
}

/// Messages of the explorer.
#[derive(Debug, Clone, PartialEq)]
pub enum ExplorerMsg {
    /// The other tab.
    Tab(ReportTab),
    /// Look at a stack, an item or the whole vault.
    Open(Scope),
    /// Show only runs of a mode (`None`: all).
    Mode(Option<studyfrog_core::run::RunMode>),
    /// Look further back or not.
    Period(Period),
    /// The numbers arrived.
    Loaded(Result<Box<Explorer>, String>),
    /// Reviews an hour or weekday needs before it is recommended.
    MinBucket(u32),
    /// Pause an item (a leech) so the schedule skips it.
    Pause(studyfrog_core::uid::Uid),
    /// Practise these items together, one after the other (a contrastive drill).
    Drill(Vec<studyfrog_core::uid::Uid>),
    /// Days the workload shows.
    Horizon(u16),
    /// Show the workload in minutes (true) or reviews.
    Minutes(bool),
    /// Set the desired retention (in thousandths) of the stack at this folder, or of the vault.
    ApplyRetention(Option<String>, u16),
    /// The settings were written: the refreshed vault, or why not.
    RetentionApplied(Result<Box<crate::state::VaultInfo>, String>),
}

/// The effect that refreshes the explorer with its current scope and period.
pub fn refresh(state: &State) -> Effect {
    Effect::Reports(EffectReports::Explore {
        scope: state.explorer.scope.clone(),
        period: state.explorer.period,
    })
}

fn ask(state: &mut State, scope: Scope, period: Period) -> Vec<Effect> {
    state.explorer.scope = scope.clone();
    state.explorer.period = period;
    vec![Effect::Reports(EffectReports::Explore { scope, period })]
}

/// Handle the explorer's messages. Practising and the retention change call the reports by value; the rest are
/// applied in place by [`apply`].
pub fn update(state: State, msg: ExplorerMsg) -> (State, Vec<Effect>) {
    match msg {
        ExplorerMsg::Drill(items) => crate::reports::drill(state, items),
        ExplorerMsg::RetentionApplied(result) => crate::reports::retention_applied(state, result),
        m => {
            let mut state = state;
            let fx = apply(&mut state, m);
            (state, fx)
        }
    }
}

/// Applies one explorer message to the state in place and returns its effects.
pub fn apply(state: &mut State, msg: ExplorerMsg) -> Vec<Effect> {
    match msg {
        ExplorerMsg::Mode(mode) => state.explorer.mode = mode,
        ExplorerMsg::Pause(uid) => {
            let status = Some(studyfrog_core::status::Status::Paused);
            let fx = crate::library_bulk::LibraryEffect::SetStatus(uid, status);
            return vec![Effect::Library(fx)];
        }
        ExplorerMsg::ApplyRetention(folder, permille) => {
            let fx = crate::library_bulk::LibraryEffect::ApplyRetention(folder, permille);
            return vec![Effect::Library(fx)];
        }
        ExplorerMsg::Horizon(days) => state.explorer.horizon = days,
        ExplorerMsg::Minutes(on) => state.explorer.minutes = on,
        ExplorerMsg::MinBucket(n) => state.explorer.min_bucket = n,
        ExplorerMsg::Tab(tab) => {
            state.explorer.tab = tab;
            if tab == ReportTab::Bio {
                state.bio.loaded = true;
                return vec![Effect::Browse(crate::effect::EffectBrowse::LoadBio)];
            }
        }
        ExplorerMsg::Open(scope) => {
            let period = state.explorer.period;
            return ask(state, scope, period);
        }
        ExplorerMsg::Period(period) => {
            let scope = state.explorer.scope.clone();
            return ask(state, scope, period);
        }
        ExplorerMsg::Loaded(Ok(data)) => state.explorer.data = Some(data),
        ExplorerMsg::Loaded(Err(e)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: format!("Could not compute the performance: {e}"),
            });
        }
        ExplorerMsg::Drill(_) | ExplorerMsg::RetentionApplied(_) => {}
    }
    Vec::new()
}
