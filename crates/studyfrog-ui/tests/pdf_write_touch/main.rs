#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0266: in write mode a touch drag writes a stroke and does not pan or zoom the page; outside
//! write mode the pan and pinch of STORY-0265 still apply; a second finger ends the stroke and adds no
//! point; each stroke records the kind of pointer that drew it (DEC-0007). The input is injected as
//! egui events into the real frame, as in `pdf_touch.rs`.

#[path = "../common/mod.rs"]
mod common;
#[path = "../pdf_frame_common/mod.rs"]
mod pdf_frame_common;
use eframe::egui::{
    self, Event, Modifiers, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase,
};
use pdf_frame_common::{Frames, frame_of, open_big, painted, run, send, settle, view};
use studyfrog_config::pdf_ink_pointer::PointerKind;
use studyfrog_ui::pdf_types::{PdfMsg, Zoom};
use studyfrog_ui::pdf_ui::ink_types::{InkMode, InkMsg};

mod touch_drag_in_write_mode_strokes_and_does_not_pan_or_zoom;
mod visible;

use visible::*;
