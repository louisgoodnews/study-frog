//! The performance explorer: where the user is in the vault, how it went, and what is one level down.

use crate::msg::MsgBrowse;
use eframe::egui::{self, RichText, Role, WidgetInfo};
use studyfrog_core::plan::item_kind_name;
use studyfrog_md::rfc3339::format_rfc3339;
use studyfrog_report::explore::{Perf, success_percent};
use studyfrog_service::explore::{Explorer, Period, Row, RowKind, Scope};
use crate::explorer_ui::ExplorerMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::{explorer_charts, home_hero, kit};

mod periods;
mod subjects;

pub use periods::*;
pub(super) use subjects::*;
