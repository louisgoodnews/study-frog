//! The hardware audit and the setup guide of the local-model panel (STORY-0206). Values that could
//! not be read say "unknown".

use eframe::egui::{self, RichText};
use studyfrog_service::ollama::audit_types::{Audit, CpuInfo, GpuInfo};
use studyfrog_service::ollama::fit::{Fit, Suggestion};
use studyfrog_service::ollama::guide::Step;
use crate::theme::palette_of;
use crate::view::kit;

mod bytes_text;
mod guide;

pub use bytes_text::*;
pub use guide::*;
