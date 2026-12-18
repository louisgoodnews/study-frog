#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Time zones, sessions and the board through the service, including a restart.

use std::fs;
use std::path::PathBuf;
use studyfrog_board::model::{MoveMode, find_card, over_limit};
use studyfrog_board::ops::BoardOp;
use studyfrog_calendar::session::{Ends, Repeat, Session};
use studyfrog_core::civil::{LocalTime, date_new};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::create::IdSource;
use studyfrog_service::kanban::{apply_board_op, board_or_default};
use studyfrog_service::planning::{
    cancel_occurrence, delete_session_checked, list_sessions, save_session_checked,
};
use studyfrog_service::session::{ServiceError, open_vault};
use studyfrog_service::timezone::{day_window_at, local_offset_minutes};

mod dir;
mod sessions_are_validated_saved_cancelled_deleted_and_survive_a_restart;

use dir::*;
