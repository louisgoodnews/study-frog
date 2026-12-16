//! The Workload tab of the reports: the simulated reviews or study minutes ahead by stage with their band, for
//! 30, 90 or 365 days, and the exam pacer of every stack with an exam ahead (STORY-0105). Every number is text.

use eframe::egui;
use studyfrog_report::forecast_sim::{DayLoad, load_total};
use studyfrog_service::analytics_plan::Plan;

use crate::explorer_ui::ExplorerMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::view::kit;
use crate::view::report_rows::{DetailRow, detail_rows};

mod forecast;
mod rows;
mod tab;

use self::forecast::forecast;
pub use self::forecast::{HORIZONS, horizon_of};
use self::rows::{row, rows_of, sum};
pub use self::tab::draw;
