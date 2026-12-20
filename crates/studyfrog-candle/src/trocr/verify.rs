//! The one read of the weights file (DEC-0103). The bytes are read once, and the approved hash is checked over those
//! same bytes, unless the verified record proves the file unchanged since its last check. The model is then built from
//! the bytes returned here, so what is checked is what is loaded.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use studyfrog_slm::recogniser::RecogniseError;
use studyfrog_slm::verified::{VerifiedRecord, may_skip};

use super::gate::sha256_hex;
use super::stat::fingerprint;

/// Reads the weights and checks them against `approved` (hex, either case). The hash is computed only when the record
/// does not prove the file unchanged; the flag in the result says whether it was. A match stores a new record. A
/// mismatch refuses with `ModelNotApproved` and clears the record.
pub fn read_verified(
    path: &Path,
    approved: &str,
    record: &mut Option<VerifiedRecord>,
) -> Result<(Vec<u8>, bool), RecogniseError> {
    let before = fingerprint(path).map_err(|e| failed(path, e))?;
    let bytes = std::fs::read(path).map_err(|e| failed(path, e))?;
    let after = fingerprint(path).map_err(|e| failed(path, e))?;
    // A change during the read leaves the fingerprint before and after different, so nothing may be trusted.
    let stable = before.is_some() && before == after;
    let skip = stable
        && record
            .as_ref()
            .is_some_and(|r| may_skip(r, path, before.as_ref()));
    if skip {
        return Ok((bytes, false));
    }
    let actual = sha256_hex(&bytes);
    if !actual.eq_ignore_ascii_case(approved) {
        *record = None;
        return Err(RecogniseError::ModelNotApproved);
    }
    *record = Some(VerifiedRecord {
        path: path.to_path_buf(),
        sha256: actual,
        fingerprint: if stable { before } else { None },
        verified_at_ns: now_ns(),
    });
    Ok((bytes, true))
}

/// Maps an I/O failure on the weights file to a recogniser error that names the file.
fn failed(path: &Path, cause: std::io::Error) -> RecogniseError {
    RecogniseError::Failed(format!("{}: {cause}", path.display()))
}

/// The current time in nanoseconds since the Unix epoch; zero when the clock reads before the epoch.
fn now_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
}
