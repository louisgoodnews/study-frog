//! The error of a service request, and its plain-language description.

use std::fmt;

use studyfrog_store::error::StoreError;

/// Why a vault could not be opened or checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    /// The path is not a folder.
    NotAFolder(String),
    /// The index folder could not be created.
    Io(String),
    /// The index failed.
    Store(StoreError),
    /// The request itself is not acceptable (empty title, not a stack, ...).
    Invalid(String),
    /// A file changed on disk since it was loaded, so saving would overwrite someone else's edit.
    Conflict(String),
}

/// Human-readable description.
pub fn describe_service_error(e: &ServiceError) -> String {
    match e {
        ServiceError::NotAFolder(p) => format!("{p} is not a folder"),
        ServiceError::Io(m) | ServiceError::Invalid(m) | ServiceError::Conflict(m) => m.clone(),
        ServiceError::Store(e) => e.to_string(),
    }
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&describe_service_error(self))
    }
}

impl std::error::Error for ServiceError {}
