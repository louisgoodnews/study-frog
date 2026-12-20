//! The gate before any model run: every file of the layout must be there, and the weights' SHA-256 must be
//! the one the owner approved. A missing approval refuses the model; nothing is downloaded here.

use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};
use studyfrog_slm::recogniser::RecogniseError;

use super::model::{ModelSpec, TROCR_FILES, WEIGHTS_FILE};

/// Read buffer for hashing, in bytes.
const BUFFER: usize = 1 << 16;

/// Check the model folder against the layout and the approved hash. Hashes the weights, so it is not free.
pub fn check_model(spec: &ModelSpec) -> Result<(), RecogniseError> {
    for name in TROCR_FILES {
        let path = spec.dir.join(name);
        if !path.is_file() {
            return Err(RecogniseError::ModelMissing(path.display().to_string()));
        }
    }
    let approved = spec
        .sha256
        .as_deref()
        .ok_or(RecogniseError::ModelNotApproved)?;
    let actual = sha256_file(&spec.dir.join(WEIGHTS_FILE))
        .map_err(|e| RecogniseError::Failed(e.to_string()))?;
    if actual.eq_ignore_ascii_case(approved) {
        Ok(())
    } else {
        Err(RecogniseError::ModelNotApproved)
    }
}

/// The SHA-256 of a file's bytes, in lower-case hex, read in blocks.
pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; BUFFER];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}
