//! Private permissions for the provider keys in a backup or a restore.

use std::path::Path;

use studyfrog_store::private_file::secure_file;

use crate::session::ServiceError;

/// Only the owner may read the keys (mode `0600` on Unix; see `studyfrog_store::private_file`).
pub fn set_private(path: &Path) -> Result<(), ServiceError> {
    secure_file(path).map_err(|e| super::io_err(path, e))
}
