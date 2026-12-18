#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Tests verifying PDF export of the comprehensive documentation example note.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use studyfrog_md::ulid::parse_ulid;
use studyfrog_pdf::doc::pdf_info;
use studyfrog_pdf::text::pdf_all_text;
use studyfrog_service::pdf_export::{ExportTarget, default_pdf_export_options, export_pdf};
use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_store::reindex::reindex;

mod tempdir;
mod test_export_complete_documentation_example_and_verify_all_elements;

use tempdir::*;
