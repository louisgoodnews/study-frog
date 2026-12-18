#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0265 criterion 6 and DEC-0008: in the touch layout every control of the PDF viewer is at
//! least 44 pt high and wide; the desktop layout keeps the density height. The controls are read
//! from the accessibility tree of the real frame, so the size is what is painted.

use studyfrog_ui::effect::EffectVault;
#[path = "../common/mod.rs"]
mod common;
#[path = "../../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;
use common::views::{App, harness};
use common::{NOW_NS, TempDir, run_to_idle, temp_dir};
use eframe::egui::{Event, Pos2, Role, TouchDeviceId, TouchId, TouchPhase};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use std::fs;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_types::PdfMsg;

mod touch_layout_every_viewer_control_is_at_least_44_points;
mod touch_min;
#[allow(unused_imports)]
use touch_layout_every_viewer_control_is_at_least_44_points::*;

use touch_min::*;
