#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The TrOCR gate: with no model configured, or with a missing folder, the model is refused without a run, so
//! the caller can offer manual entry (DEC-0049, option 7). No model is needed for these tests.

use std::path::PathBuf;

use studyfrog_candle::trocr::{ModelSpec, trocr_open};
use studyfrog_slm::recogniser::RecogniseError;

#[test]
fn no_configured_folder_is_refused() {
    let refused = trocr_open(None, &mut None);
    assert!(matches!(refused, Err(RecogniseError::ModelMissing(_))));
}

#[test]
fn a_missing_folder_is_refused_before_any_hash() {
    let spec = ModelSpec {
        dir: PathBuf::from("/nonexistent/studyfrog-trocr-test"),
        sha256: None,
    };
    let refused = trocr_open(Some(&spec), &mut None);
    assert!(matches!(refused, Err(RecogniseError::ModelMissing(_))));
}
