//! Plans the deletion of a folder or file, counting the items and stacks it removes.

use std::fs;

use studyfrog_md::doc::Doc;
use studyfrog_md::parse::parse_doc;
use studyfrog_store::stackmap::STACK_FILE;

use crate::folder_ops_path::{check_not_root_or_essential, sanitize_rel_path};
use crate::folder_ops_types::DeletePlan;
use crate::folder_ops_walk::walk_rel_files;
use crate::session::{ServiceError, VaultSession};

/// Wraps an I/O error about one path as a service error.
fn io_err(path: &str, err: &std::io::Error) -> ServiceError {
    ServiceError::Io(format!("{path}: {err}"))
}

/// Plan deleting a folder or file.
pub fn plan_delete(session: &VaultSession, target: &str) -> Result<DeletePlan, ServiceError> {
    let clean = sanitize_rel_path(target)?;
    check_not_root_or_essential(&clean)?;
    let full = session.root.join(&clean);
    if !full.exists() {
        return Err(ServiceError::Invalid(format!("\"{clean}\" does not exist")));
    }
    let is_folder = full.is_dir();
    let files_to_delete = if is_folder {
        walk_rel_files(&session.root, &clean)?
    } else {
        vec![clean.clone()]
    };
    let mut items_count = 0;
    let mut stacks_count = 0;
    for rel in &files_to_delete {
        if rel.rsplit('/').next() == Some(STACK_FILE) {
            stacks_count += 1;
        } else if rel.to_lowercase().ends_with(".md") {
            let text = fs::read_to_string(session.root.join(rel)).map_err(|e| io_err(rel, &e))?;
            if let Ok(doc) = parse_doc(&text)
                && !matches!(doc, Doc::Stack(_))
            {
                items_count += 1;
            }
        }
    }
    Ok(DeletePlan {
        target: clean,
        is_folder,
        files_count: files_to_delete.len(),
        items_count,
        stacks_count,
        files_to_delete,
    })
}
