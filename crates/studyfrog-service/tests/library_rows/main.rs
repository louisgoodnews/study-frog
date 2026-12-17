#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The rows of the library list, built from a real vault, and queries run over them.

use std::fs;
use std::path::PathBuf;
use studyfrog_core::memory::MemState;
use studyfrog_core::query_eval::run;
use studyfrog_core::query_parse::parse_query;
use studyfrog_core::review::{Rating, Review};
use studyfrog_core::status::Status;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_core::views::{ViewEvent, ViewKind};
use studyfrog_service::library_rows::{LibraryItem, load_library_rows};
use studyfrog_service::session::open_vault;
use studyfrog_store::schedule::{StoredMem, insert_review_timed, save_mem_state};
use studyfrog_store::views::insert_view;

mod day;
mod every_item_has_a_row_with_what_a_query_can_ask;

use day::*;
