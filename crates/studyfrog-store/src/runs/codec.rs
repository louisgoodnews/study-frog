//! Errors and identifiers read back from stored run rows.

use crate::error::StoreError;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::parse_ulid;

/// Build the error for a stored value that cannot be read back.
pub(crate) fn corrupt(what: &str, value: &str) -> StoreError {
    StoreError::Corrupt(format!("{what}: {value:?}"))
}

/// The uid stored as text, or a corrupt-value error.
pub(crate) fn uid_of(text: &str) -> Result<Uid, StoreError> {
    parse_ulid(text).ok_or_else(|| corrupt("ulid", text))
}
