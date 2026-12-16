//! Runs one PDF export: checks, scope, layout, then the atomic write.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use studyfrog_pdf::error::describe_pdf_error;
use studyfrog_pdf::write::geometry::PageGeometry;
use studyfrog_pdf::write::{LayoutOptions, layout_document, write_pdf};

use crate::pdf_export_doc::convert_doc_to_blocks;
use crate::pdf_export_plan::plan_pdf_export;
use crate::pdf_export_scope::resolve_target_scope;
use crate::pdf_export_types::{
    ExportProgress, ExportTarget, PdfExportError, PdfExportOptions, PdfExportOutcome,
};
use crate::session::VaultSession;

use super::checks::{check_cancelled, is_hostile_path};
use super::write::atomic_write_pdf;

/// Execute a PDF export safely, writing atomically to the destination path.
pub fn execute_pdf_export(
    session: &VaultSession,
    target: &ExportTarget,
    options: &PdfExportOptions,
    destination: &Path,
    cancel: Option<&AtomicBool>,
    mut on_progress: Option<&mut dyn FnMut(ExportProgress)>,
) -> Result<PdfExportOutcome, PdfExportError> {
    is_hostile_path(destination, session)?;
    check_cancelled(cancel)?;

    let scope = resolve_target_scope(session, target)?;
    let total = scope.uids.len();

    let mut warnings = Vec::new();
    for (processed, uid) in scope.uids.iter().enumerate() {
        check_cancelled(cancel)?;
        if let Some(ref mut cb) = on_progress {
            cb(ExportProgress {
                current: processed,
                total,
            });
        }
        let _ = convert_doc_to_blocks(
            session,
            *uid,
            &Default::default(),
            options.show_answers,
            &mut warnings,
        );
    }

    if let Some(ref mut cb) = on_progress {
        cb(ExportProgress {
            current: total,
            total,
        });
    }

    let plan = plan_pdf_export(session, target, options)?;
    warnings.extend(plan.warnings);

    check_cancelled(cancel)?;

    let layout_options = LayoutOptions {
        geometry: PageGeometry {
            size: options.page_size,
            margins: options.margins,
            header_height: 36.0,
            footer_height: 36.0,
        },
        title: Some(plan.title.clone()),
        author: Some("StudyFrog".to_string()),
        vault_name: session
            .root
            .file_name()
            .and_then(|n| n.to_str())
            .map(ToString::to_string),
        page_numbers: options.page_numbers,
        font_size: options.font_size,
    };

    let paged = layout_document(&plan.blocks, &layout_options);
    let page_count = paged.pages.len();

    check_cancelled(cancel)?;

    let pdf_bytes = write_pdf(&paged, &layout_options)
        .map_err(|e| PdfExportError::Pdf(describe_pdf_error(&e)))?;

    check_cancelled(cancel)?;

    atomic_write_pdf(destination, &pdf_bytes)?;

    Ok(PdfExportOutcome {
        destination: destination.to_path_buf(),
        bytes_written: pdf_bytes.len(),
        pages: page_count,
        item_count: total,
        warnings,
    })
}
