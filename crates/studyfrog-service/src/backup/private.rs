//! Private permissions for the provider keys in a backup or a restore.

use std::path::Path;

use crate::session::ServiceError;

/// Only the owner may read the keys.
#[cfg(unix)]
pub fn set_private(path: &Path) -> Result<(), ServiceError> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
        .map_err(|e| super::io_err(path, e))
}

/// Only the owner may read the keys. Off Unix there are no mode bits to set.
#[cfg(not(unix))]
pub fn set_private(_path: &Path) -> Result<(), ServiceError> {
    Ok(())
}
