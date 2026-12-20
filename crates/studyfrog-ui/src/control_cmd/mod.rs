//! The commands of the control protocol (STORY-0124) as plain data, and what each one may change.
//! Parsing is in `control_parse`, the messages each command becomes in `control_plan`.

use std::path::PathBuf;
use studyfrog_core::event::Difficulty;
use studyfrog_core::review::Rating;
use studyfrog_service::create_more::NewKind;
use crate::state::Screen;
pub mod board;
pub mod calendar;
pub mod diary;
pub mod homework;
pub mod ollama;
pub mod screens;
pub mod speech;
pub mod trash;
pub mod ui;
pub mod wizard;
pub use homework::{HomeworkCmd, HomeworkNew};
pub use trash::TrashCmd;
pub use crate::control_logs::LogsQuery;
pub use crate::control_policy::{Class, ControlPolicy, allowed, class_of, policy_default};

mod request;
mod edittarget;

pub use request::*;
pub use edittarget::*;
