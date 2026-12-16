//! Plans the creation of a new folder.

use crate::folder_ops_path::{check_not_root_or_essential, sanitize_rel_path};
use crate::folder_ops_types::CreateFolderPlan;
use crate::session::{ServiceError, VaultSession};

/// Plan creation of a new folder.
pub fn plan_create_folder(
    session: &VaultSession,
    rel: &str,
) -> Result<CreateFolderPlan, ServiceError> {
    let clean = sanitize_rel_path(rel)?;
    check_not_root_or_essential(&clean)?;
    let target = session.root.join(&clean);
    if target.exists() {
        return Err(ServiceError::Invalid(format!("\"{clean}\" already exists")));
    }
    Ok(CreateFolderPlan { path: clean })
}
