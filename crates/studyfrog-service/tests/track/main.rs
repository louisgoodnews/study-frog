#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! What creating an item leaves on the board and the calendar, and the reminders that follow.

use std::fs;
use std::path::PathBuf;
use studyfrog_calendar::session::EventKind;
use studyfrog_core::civil::{date_new, utc_to_local};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::create::IdSource;
use studyfrog_service::create_more::{NewItem, NewKind};
use studyfrog_service::kanban::board_or_default;
use studyfrog_service::planning::list_sessions;
use studyfrog_service::reminders::take_due_reminders;
use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_service::track::{DueDate, create_tracked};

mod dir;
mod each_reminder_comes_once_when_its_time_has_come;

use dir::*;
