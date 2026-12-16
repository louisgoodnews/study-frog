//! The Leeches tab of the reports, and the same lists on a stack's Reports tab: items that keep failing with the
//! reasons, and pairs that seem to interfere, each with actions to open, rewrite, pause or drill (STORY-0104).
use crate::msg::MsgBrowse;

use eframe::egui;
use studyfrog_report::leech::LeechReason;
use studyfrog_service::analytics_leech::{LeechRow, PairRow};

use crate::explorer_ui::ExplorerMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::view::{kit, kit_card};

mod lists;
mod rows;
mod tab;
mod text;

pub use self::lists::{in_stack, lists};
use self::rows::{leech_row, pair_row};
pub use self::tab::draw;
use self::text::{facts, reason};
