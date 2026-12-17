//! The preview half of the import dialog: counts, warnings, item preview, duplicate policies, and the Import action.

use eframe::egui::{self, RichText, vec2};
use studyfrog_service::xfer_plan::{Policy, Verdict};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::transfer_ui::TransferMsg;
use crate::view::kit;

mod send;
mod preview;

pub(super) use send::*;
pub use preview::*;
