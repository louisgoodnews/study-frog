#![allow(dead_code, unused_imports, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! The vault, participants, sources, providers and fake model shared by the classroom tests.

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use studyfrog_agent::lecture_prompt::PromptMessage;
use studyfrog_agent::provider::{Protocol, Provider};
use studyfrog_core::classroom::{Participant, SourceKind, SourceRef};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::classroom_context::Lecture;
use studyfrog_service::classroom_material::pdf_source_uid;
use studyfrog_service::classroom_task::{Assignees, assign_task};
use studyfrog_service::classroom_turns::start_session;
use studyfrog_service::create::IdSource;
use studyfrog_service::pdf_export::{ExportTarget, default_pdf_export_options, export_pdf};
use studyfrog_service::pdfs::index_pdfs_fully;
use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_store::classroom_store::load_session;
use studyfrog_store::reindex::reindex;

mod at;
mod fake;

pub use at::*;
pub use fake::*;
