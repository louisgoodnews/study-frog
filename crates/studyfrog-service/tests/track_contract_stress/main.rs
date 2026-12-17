#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Empirical challenge & stress tests for `studyfrog-service::track` contract across all item kinds.

use std::fs;
use std::path::PathBuf;
use studyfrog_calendar::session::{Ends, EventKind, Repeat};
use studyfrog_core::civil::date_new;
use studyfrog_core::priority::Priority;
use studyfrog_core::uid::Uid;
use studyfrog_md::parse::parse_doc;
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::create::IdSource;
use studyfrog_service::create_more::{NewItem, NewKind};
use studyfrog_service::planning::list_sessions;
use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_service::track::{DueDate, create_tracked};

mod dir;
mod none_due_date_does_not_create_deadline_session;

use dir::*;
