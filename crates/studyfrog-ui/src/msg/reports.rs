//! Report and achievement results.

use studyfrog_core::uid::Uid;
use studyfrog_service::achievements::AchievementReport;
use studyfrog_service::format_suggest_run::RunSuggestion;
use studyfrog_service::reports::ReportBundle;

/// Report and achievement results.
#[derive(Debug, Clone, PartialEq)]
pub enum MsgReports {
    /// The reports were computed.
    ReportsBuilt(Result<Box<ReportBundle>, String>),
    /// The achievements were measured.
    AchievementsChecked(Result<AchievementReport, String>),
    /// The end-of-run format suggestion for a run was read (STORY-0329 criterion 7).
    FormatSuggested(Uid, Result<Option<RunSuggestion>, String>),
}
