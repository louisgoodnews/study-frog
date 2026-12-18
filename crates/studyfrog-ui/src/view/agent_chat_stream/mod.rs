//! Real-time Server-Sent Events token streaming renderer for chat views (Section 4.5).
//!
//! Complies strictly with Invariant P1 (zero inherent impls) and P6 (<= 250 LOC).

use eframe::egui::{self, RichText};
pub use studyfrog_agent::model_provider::StreamChunk;
use crate::theme::{Palette, tint};

mod chatstreamstate;
mod render_chat_stream;

pub use chatstreamstate::*;
pub use render_chat_stream::*;
