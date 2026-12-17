#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Export and import: formats, the round trip, the dry run, duplicates and hostile files.

use std::fs;
use std::path::PathBuf;
use studyfrog_core::review::{Rating, Review};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::create::IdSource;
use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_service::xfer_export::{export_bundle, export_json_zip};
use studyfrog_service::xfer_import::{Policy, Verdict, apply_import, counts, plan_import};
use studyfrog_service::xfer_json::{from_json, to_json};
use studyfrog_service::xfer_zip::read_zip;
use studyfrog_store::schedule::{insert_review, load_mem_state};

mod dir;
mod scheduling_travels_only_in_the_advanced_export_and_is_written_only_when_asked;

use dir::*;
