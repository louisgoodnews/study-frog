//! The layout check before any model run: every file of the layout must be in the model folder. Nothing is
//! downloaded here, and the approved hash is checked by the single read in `verify.rs`.

use sha2::{Digest, Sha256};
use studyfrog_slm::recogniser::RecogniseError;

use super::model::{ModelSpec, TROCR_FILES};

/// Checks that every file of the layout is in the model folder. Refuses with the first missing path.
pub fn check_layout(spec: &ModelSpec) -> Result<(), RecogniseError> {
    for name in TROCR_FILES {
        let path = spec.dir.join(name);
        if !path.is_file() {
            return Err(RecogniseError::ModelMissing(path.display().to_string()));
        }
    }
    Ok(())
}

/// The SHA-256 of `bytes`, in lower-case hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
