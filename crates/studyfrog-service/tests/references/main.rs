#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0212: the services follow the membership. An item referenced by a second stack counts there, is queued once in
//! a run, shows in that stack's report and library column, and travels through JSON, CSV and an import.

use std::fs;
use std::path::PathBuf;
use studyfrog_core::plan::{RunPlan, plan_sequential};
use studyfrog_core::run::RunMode;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::create::IdSource;
use studyfrog_service::explore::{Period, Scope, explore};
use studyfrog_service::library_rows::load_library_rows;
use studyfrog_service::queue::{NewRun, new_run};
use studyfrog_service::session::open_vault;
use studyfrog_service::stack_summary::stack_summary;
use studyfrog_service::xfer_csv::to_csv;
use studyfrog_service::xfer_export::export_bundle;
use studyfrog_service::xfer_import::{Policy, apply_import};
use studyfrog_service::xfer_json::{from_json, to_json};

mod a_vault_without_references_behaves_exactly_as_the_folders_say;
mod now;

use now::*;
