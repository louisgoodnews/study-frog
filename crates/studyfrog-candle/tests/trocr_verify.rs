#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The checked read of the weights (DEC-0103) on a small temporary file, so no model is needed: a second read of an
//! unchanged file skips the hash only once the record is past the racy window; a change inside the window is hashed;
//! a change of an aged file is refused and clears the record.

use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::time::Duration;

use sha2::{Digest, Sha256};
use studyfrog_candle::trocr::read_verified;
use studyfrog_slm::recogniser::RecogniseError;
#[cfg(unix)]
use studyfrog_slm::verified::{RACY_WINDOW_NS, VerifiedRecord};

const FIRST: &[u8] = b"approved weights, first";
const SECOND: &[u8] = b"other weights, second!";

/// A fresh file in a per-test folder under the system temporary directory.
fn file_with(test: &str, content: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("studyfrog-verify-{}-{test}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("model.safetensors");
    std::fs::write(&path, content).unwrap();
    path
}

fn hex_of(content: &[u8]) -> String {
    Sha256::digest(content)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Makes the record look checked long after the file's change time, as a real record is after a few seconds.
#[cfg(unix)]
fn age(record: &mut Option<VerifiedRecord>) {
    let rec = record.as_mut().expect("a record to age");
    let ctime = rec.fingerprint.expect("a fingerprint to age").ctime_ns;
    rec.verified_at_ns = ctime + RACY_WINDOW_NS + 1_000_000_000;
}

/// Lets the clock move past the change time, so a later write certainly changes it.
#[cfg(unix)]
#[allow(clippy::disallowed_methods)] // a test waits on the file clock on purpose
fn tick() {
    std::thread::sleep(Duration::from_millis(50));
}

#[test]
fn the_first_read_hashes_and_records_the_check() {
    let path = file_with("first", FIRST);
    let mut record = None;
    let (bytes, hashed) = read_verified(&path, &hex_of(FIRST), &mut record).unwrap();
    assert_eq!(bytes, FIRST);
    assert!(hashed);
    #[cfg(unix)]
    assert!(record.is_some_and(|r| r.fingerprint.is_some()));
    #[cfg(not(unix))]
    assert!(record.is_some_and(|r| r.fingerprint.is_none()));
}

#[cfg(not(unix))]
#[test]
fn on_non_unix_repeat_reads_always_rehash() {
    let path = file_with("non-unix-repeat", FIRST);
    let approved = hex_of(FIRST);
    let mut record = None;
    let (_, first_hashed) = read_verified(&path, &approved, &mut record).unwrap();
    let (bytes, second_hashed) = read_verified(&path, &approved, &mut record).unwrap();
    assert_eq!(bytes, FIRST);
    assert!(first_hashed);
    assert!(second_hashed);
    assert!(record.is_some_and(|r| r.fingerprint.is_none()));
}

#[test]
fn a_recheck_inside_the_racy_window_hashes_again() {
    let path = file_with("racy", FIRST);
    let mut record = None;
    read_verified(&path, &hex_of(FIRST), &mut record).unwrap();
    let (_, hashed) = read_verified(&path, &hex_of(FIRST), &mut record).unwrap();
    assert!(hashed);
}

#[cfg(unix)]
#[test]
fn an_unchanged_file_past_the_racy_window_skips_the_hash() {
    let path = file_with("skip", FIRST);
    let mut record = None;
    read_verified(&path, &hex_of(FIRST), &mut record).unwrap();
    age(&mut record);
    let (bytes, hashed) = read_verified(&path, &hex_of(FIRST), &mut record).unwrap();
    assert_eq!(bytes, FIRST);
    assert!(!hashed);
}

#[test]
fn a_change_inside_the_racy_window_is_caught_by_the_hash() {
    let path = file_with("inside", FIRST);
    let approved = hex_of(FIRST);
    let mut record = None;
    read_verified(&path, &approved, &mut record).unwrap();
    replace(&path, SECOND);
    let refused = read_verified(&path, &approved, &mut record);
    assert_eq!(refused, Err(RecogniseError::ModelNotApproved));
    assert!(record.is_none());
}

#[cfg(unix)]
#[test]
fn a_changed_file_past_the_racy_window_is_refused_and_clears_the_record() {
    let path = file_with("changed", FIRST);
    let approved = hex_of(FIRST);
    let mut record = None;
    read_verified(&path, &approved, &mut record).unwrap();
    age(&mut record);
    tick();
    replace(&path, SECOND);
    let refused = read_verified(&path, &approved, &mut record);
    assert_eq!(refused, Err(RecogniseError::ModelNotApproved));
    assert!(record.is_none());
}

/// Writes new content over the file, as an edit or a model download would.
fn replace(path: &Path, content: &[u8]) {
    std::fs::write(path, content).unwrap();
}
