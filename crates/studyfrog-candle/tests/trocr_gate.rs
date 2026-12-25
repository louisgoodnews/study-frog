#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Gate checks for TrOCR weights verification (DEC-0103): single-read hashing, layout refusal, and
//! Windows always-rehash behaviour when no change-time fingerprint is available.

use std::fs;
use std::path::PathBuf;

use sha2::{Digest, Sha256};
use studyfrog_candle::trocr::approved::{FOLDER, SHA256 as APPROVED_SHA, open_approved};
use studyfrog_candle::trocr::{ModelSpec, read_verified, trocr_open};
use studyfrog_slm::recogniser::RecogniseError;
use studyfrog_slm::verified::VerifiedRecord;

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn temp_dir(label: &str) -> TempDir {
    let path = std::env::temp_dir().join(format!(
        "studyfrog-trocr-gate-{label}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    TempDir(path)
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn write_layout(dir: &std::path::Path, weights: &[u8]) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("config.json"), b"{}").unwrap();
    fs::write(dir.join("tokenizer.json"), b"{}").unwrap();
    fs::write(dir.join("model.safetensors"), weights).unwrap();
}

#[test]
fn single_read_verifies_once_and_rejects_tampered_weights() {
    let dir = temp_dir("rehash");
    let weights = dir.0.join("model.safetensors");
    let good = b"authentic-trocr-weights-payload";
    let bad = b"tampered!-trocr-weights-payload";
    assert_eq!(good.len(), bad.len());
    fs::write(&weights, good).unwrap();
    let hash = sha256_hex(good);

    let mut record: Option<VerifiedRecord> = None;
    let (bytes, hashed) = read_verified(&weights, &hash, &mut record).unwrap();
    assert_eq!(bytes, good);
    assert!(hashed);
    assert_eq!(record.as_ref().unwrap().sha256, hash);

    #[cfg(not(unix))]
    {
        assert!(
            record.as_ref().unwrap().fingerprint.is_none(),
            "Windows has no change-time fingerprint (DEC-0103)"
        );
        let (again, hashed_again) = read_verified(&weights, &hash, &mut record).unwrap();
        assert_eq!(again, good);
        assert!(
            hashed_again,
            "Windows must re-hash weights on every Convert (DEC-0103)"
        );
    }

    fs::write(&weights, bad).unwrap();
    let err = read_verified(&weights, &hash, &mut record).unwrap_err();
    assert_eq!(err, RecogniseError::ModelNotApproved);
    assert!(record.is_none(), "mismatch clears VerifiedRecord");
}

#[test]
fn trocr_open_and_open_approved_enforce_layout_and_hash_gate() {
    let dir = temp_dir("gate");
    let mut record: Option<VerifiedRecord> = None;
    assert!(matches!(
        trocr_open(None, &mut record),
        Err(RecogniseError::ModelMissing(_))
    ));
    assert!(matches!(
        open_approved(&dir.0, &mut record),
        Err(RecogniseError::ModelMissing(_))
    ));

    let model_dir = dir.0.join(FOLDER);
    write_layout(&model_dir, b"unapproved-bytes");
    let no_hash = ModelSpec {
        dir: model_dir.clone(),
        sha256: None,
    };
    assert!(matches!(
        trocr_open(Some(&no_hash), &mut record),
        Err(RecogniseError::ModelNotApproved)
    ));

    let fake_approved = sha256_hex(b"expected-weights");
    assert_ne!(fake_approved, APPROVED_SHA);
    let err = open_approved(&dir.0, &mut record).err().unwrap();
    assert_eq!(err, RecogniseError::ModelNotApproved);
    assert!(record.is_none());
}
