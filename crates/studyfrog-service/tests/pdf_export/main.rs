#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Tests for PDF export use cases: single items, cards/questions, options, and stack exports.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use studyfrog_md::ulid::parse_ulid;
use studyfrog_pdf::text::pdf_all_text;
use studyfrog_pdf::write::PageSize;
use studyfrog_service::pdf_export::{
    ExportTarget, default_pdf_export_options, export_pdf, plan_pdf_export,
};
use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_store::reindex::reindex;

mod dir;
mod export_stack_with_substacks_and_referenced_items_each_once;

use dir::*;
