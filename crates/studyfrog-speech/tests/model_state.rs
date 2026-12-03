//! Integration test of the speech crate.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use studyfrog_speech::model::{MODEL_FILES, ModelState, check_installed};

/// A fresh directory under the system temp dir, unique to this test process and name.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("studyfrog-speech-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Creates each file at its recorded size as a sparse file, so no large data is written.
fn install_all(dir: &Path) {
    for file in &MODEL_FILES {
        let f = File::create(dir.join(file.name)).unwrap();
        f.set_len(file.size.unwrap_or(1024)).unwrap();
    }
}

#[test]
fn empty_directory_reports_the_first_file_missing() {
    let dir = scratch("empty");
    assert_eq!(
        check_installed(&dir),
        ModelState::Missing("model.onnx".to_string())
    );
}

#[test]
fn all_files_at_recorded_sizes_are_installed() {
    let dir = scratch("full");
    install_all(&dir);
    assert_eq!(check_installed(&dir), ModelState::Installed);
}

#[test]
fn a_file_with_the_wrong_size_is_missing() {
    let dir = scratch("short");
    install_all(&dir);
    let f = File::create(dir.join("voices.bin")).unwrap();
    f.set_len(10).unwrap();
    assert_eq!(
        check_installed(&dir),
        ModelState::Missing("voices.bin".to_string())
    );
}

#[test]
fn a_directory_in_place_of_a_file_is_missing() {
    let dir = scratch("dir-in-place");
    install_all(&dir);
    fs::remove_file(dir.join("tokens.txt")).unwrap();
    fs::create_dir(dir.join("tokens.txt")).unwrap();
    assert_eq!(
        check_installed(&dir),
        ModelState::Missing("tokens.txt".to_string())
    );
}
