#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Tests for PDF export safety: hostile paths, cancellation, progress reporting, missing images, and wikilinks.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use studyfrog_md::ulid::parse_ulid;
use studyfrog_pdf::text::pdf_all_text;
use studyfrog_service::pdf_export::{
    ExportProgress, ExportTarget, PdfExportError, default_pdf_export_options, execute_pdf_export,
    export_pdf,
};
use studyfrog_service::session::{VaultSession, open_vault};
use studyfrog_store::reindex::reindex;

mod dir;
mod missing_picture_is_labelled_gap_and_reported_without_aborting;

use dir::*;
