//! The whole UI state as plain data. No egui types, no I/O.

use studyfrog_core::settings::AppSettings;
pub use studyfrog_service::session::VaultInfo;
use studyfrog_service::achievements::AchievementReport;
use studyfrog_service::home::HomeSummary;
use studyfrog_service::reports::ReportBundle;
use crate::chrome::Chrome;
use crate::editor::Editor;
use crate::graph::GraphState;
use crate::kanban::Kanban;
use crate::modal::{Modal, Toast};
use crate::planner::Planner;
use crate::reading_test::ReadingTest;
use crate::setup::Rehearse;
pub use studyfrog_store::overview::ItemRow;
mod types;
pub use types::{Notice, NoticeKind, Screen};

mod selection;
mod model;

pub use selection::*;
pub use model::*;
