//! The eframe application: glue between the model, the worker and the window.

pub mod frame_times;
mod viewport;
use eframe::egui;
use viewport::viewport_for;
use crate::effect::{Effect, EffectVault};
use crate::host::{Host, extensions_of};
use crate::model::{Model, apply, frame};
use crate::notify::log_new;
use crate::runtime::{Runtime, send_effect, spawn};

mod studyfrogapp;
mod app_ui;

pub use studyfrogapp::*;
pub use app_ui::*;
