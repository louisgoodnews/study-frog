#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The control protocol's pure parser and policy: words and JSON to commands.

use serde_json::json;
use studyfrog_core::event::Difficulty;
use studyfrog_core::review::Rating;
use studyfrog_core::run::RunMode;
use studyfrog_service::create_more::NewKind;
use studyfrog_ui::control_cmd::*;
use studyfrog_ui::control_parse::{parse_request, parse_words, tokenize};
use studyfrog_ui::setup::Preset;
use studyfrog_ui::state::Screen;
use studyfrog_ui::transfer_types::Format;

mod cmd;
mod transfer_logs_and_screenshot;

use cmd::*;
