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

fn ask(state: State, scope: Scope, period: Period) -> (State, Vec<Effect>) {
    let explorer = ExplorerState {
        scope: scope.clone(),
        period,
        ..state.explorer.clone()
    };
    (
        State { explorer, ..state },
        vec![Effect::Reports(EffectReports::Explore { scope, period })],
    )
}

/// The effect that refreshes the explorer with its current scope and period.
pub fn refresh(state: &State) -> Effect {
    Effect::Reports(EffectReports::Explore {
        scope: state.explorer.scope.clone(),
        period: state.explorer.period,
    })
}

/// Handle the explorer's messages.
pub fn update(state: State, msg: ExplorerMsg) -> (State, Vec<Effect>) {
    match msg {
        ExplorerMsg::Mode(mode) => {
            let explorer = ExplorerState {
                mode,
                ..state.explorer.clone()
            };
            (State { explorer, ..state }, Vec::new())
        }
        ExplorerMsg::Pause(uid) => {
            let status = Some(studyfrog_core::status::Status::Paused);
            let fx = crate::library_bulk::LibraryEffect::SetStatus(uid, status);
            (state, vec![Effect::Library(fx)])
        }
        ExplorerMsg::Drill(items) => crate::reports::drill(state, items),
        ExplorerMsg::ApplyRetention(folder, permille) => {
            let fx = crate::library_bulk::LibraryEffect::ApplyRetention(folder, permille);
            (state, vec![Effect::Library(fx)])
        }
        ExplorerMsg::RetentionApplied(result) => crate::reports::retention_applied(state, result),
        ExplorerMsg::Horizon(days) => {
            let mut state = state;
            state.explorer.horizon = days;
            (state, Vec::new())
        }
        ExplorerMsg::Minutes(on) => {
            let mut state = state;
            state.explorer.minutes = on;
            (state, Vec::new())
        }
        ExplorerMsg::MinBucket(n) => {
            let explorer = ExplorerState {
                min_bucket: n,
                ..state.explorer.clone()
            };
            (State { explorer, ..state }, Vec::new())
        }
        ExplorerMsg::Tab(tab) => {
            let explorer = ExplorerState {
                tab,
                ..state.explorer.clone()
            };
            let mut bio = state.bio.clone();
            let fx = if tab == ReportTab::Bio {
                bio.loaded = true;
                vec![Effect::Browse(crate::effect::EffectBrowse::LoadBio)]
            } else {
                Vec::new()
            };
            (
                State {
                    explorer,
                    bio,
                    ..state
                },
                fx,
            )
        }
        ExplorerMsg::Open(scope) => {
            let period = state.explorer.period;
            ask(state, scope, period)
        }
        ExplorerMsg::Period(period) => {
            let scope = state.explorer.scope.clone();
            ask(state, scope, period)
        }
        ExplorerMsg::Loaded(Ok(data)) => {
            let explorer = ExplorerState {
                data: Some(data),
                ..state.explorer.clone()
            };
            (State { explorer, ..state }, Vec::new())
        }
        ExplorerMsg::Loaded(Err(e)) => {
            let notice = Some(Notice {
                kind: NoticeKind::Error,
                text: format!("Could not compute the performance: {e}"),
            });
            (State { notice, ..state }, Vec::new())
        }
    }
}
