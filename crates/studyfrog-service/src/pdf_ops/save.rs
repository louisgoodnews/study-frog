//! Writes the pages of a plan as a new PDF, with marks and properties applied.

use std::sync::Arc;

use studyfrog_pdf::annotate::pdf_with_marks;
use studyfrog_pdf::edit::pdf_build;
use studyfrog_pdf::error::describe_pdf_error;

use crate::session::{ServiceError, VaultSession};

use super::io::{read_source, write_new};
use super::paths::{invalid, target_of};
use super::remap::remap;
use super::types::{SaveRequest, SavedCopy};

/// Write the pages of the plan as a new PDF.
pub fn save_pdf_copy(session: &VaultSession, req: &SaveRequest) -> Result<SavedCopy, ServiceError> {
    let target = target_of(&session.root, &req.out)?;
    let sources = req
        .sources
        .iter()
        .map(|s| read_source(&session.root, s))
        .collect::<Result<Vec<_>, _>>()?;
    let built = pdf_build(&sources, &req.plan).map_err(|e| invalid(describe_pdf_error(&e)))?;
    let marks = remap(&req.marks, &req.plan);
    let (bytes, skipped) = if marks.is_empty() && req.props.is_none() {
        (built, 0)
    } else {
        let copy = pdf_with_marks(&Arc::new(built), &marks, req.props.as_ref())
            .map_err(|e| invalid(describe_pdf_error(&e)))?;
        (copy.bytes, copy.skipped)
    };
    write_new(&target, &bytes)?;
    Ok(SavedCopy {
        path: req.out.clone(),
        pages: req.plan.len(),
        skipped_marks: skipped,
    })
}
