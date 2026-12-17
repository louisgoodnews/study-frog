//! The PDF export dialog view with layout options, live preview, and file destination picker.

use eframe::egui::{self, Key, RichText, Role, WidgetInfo};
use studyfrog_pdf::write::PageSize;
use studyfrog_service::pdf_export::ExportTarget;
use crate::modal::ModalMsg;
use crate::msg::Msg;
use crate::pdf_export_types::{
    PdfExportMsg, PdfExportState, margins_narrow, margins_normal, margins_wide,
};
use crate::pdf_types::PdfMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::icons::{Glyph, icon_button};
use crate::view::widgets::text_field;

mod send;
mod bottom_actions;

pub(super) use send::*;
pub use bottom_actions::*;
