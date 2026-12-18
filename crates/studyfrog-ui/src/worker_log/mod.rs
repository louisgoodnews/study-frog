//! What the worker writes to the application log besides notices (STORY-0122): every effect that
//! failed, import and export outcomes with their diagnostics and warnings, and effects that took
//! long. Pure: the lines are chosen here and written by `exec_log`.

use crate::msg::MsgBrowse;
use crate::msg::MsgEditor;
use crate::msg::MsgGraph;
use crate::msg::MsgImport;
use crate::msg::MsgRehearsal;
use crate::msg::MsgReports;
use crate::msg::MsgVault;
use std::fmt::Write as _;
use studyfrog_service::logging::LogLevel;
use crate::effect::Effect;
use crate::library_ui::LibraryMsg;
use crate::msg::Msg;
use crate::pdf_types::PdfMsg;
use crate::transfer_ui::TransferMsg;
#[cfg(test)]
mod tests;

mod slow_ms;
mod transfer_lines;

pub use slow_ms::*;
pub use transfer_lines::*;
