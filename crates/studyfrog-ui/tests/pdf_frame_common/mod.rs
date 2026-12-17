#![allow(dead_code, unused_imports, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! A 500-page PDF open in the viewer, driven frame by frame through a bare `egui::Context`
//! (STORY-0085): real input events, real layout and tessellation, the real worker for pictures.

use studyfrog_ui::effect::EffectVault;
#[path = "../../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;
use crate::common::{TempDir, run_to_idle, temp_dir};
use eframe::egui::{self, Event, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase};
use std::fs;
use std::time::Instant;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply, frame};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_types::{PageKey, PdfEffect, PdfMsg, PdfView, is_thumb};

mod pages;
mod timed_frame;

pub use pages::*;
pub use timed_frame::*;
