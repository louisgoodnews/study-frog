//! STORY-0320, DEC-0035: the default selection is Parakeet, and the fallback is Whisper when the chosen model's files
//! are missing. The presence check runs on real folders under a scratch directory.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use studyfrog_speech::choice::{SpeechModel, chosen_from, resolve};
use studyfrog_speech::choice_text::{in_use_message, no_model_message};
use studyfrog_speech::stt_model::{SttPaths, model_dir, present_in, required_files};

/// A fresh directory under the system temp dir, unique to this test process and name.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("studyfrog-chooser-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Writes every file a model needs into its folder under `root`.
fn write_model(root: &Path, model: SpeechModel) {
    let paths = SttPaths {
        binary: PathBuf::new(),
        lib_dir: PathBuf::new(),
        models_root: root.to_path_buf(),
    };
    let dir = model_dir(&paths, model);
    fs::create_dir_all(&dir).unwrap();
    for name in required_files(model) {
        File::create(dir.join(name)).unwrap();
    }
}

#[test]
fn nothing_saved_selects_parakeet() {
    assert_eq!(chosen_from(None), SpeechModel::Parakeet);
}

#[test]
fn a_saved_choice_is_selected_and_an_unknown_one_falls_back_to_parakeet() {
    assert_eq!(
        chosen_from(Some("whisper-small-int8")),
        SpeechModel::Whisper
    );
    assert_eq!(chosen_from(Some("no-such-model")), SpeechModel::Parakeet);
}

#[test]
fn a_missing_chosen_model_falls_back_to_whisper_when_whisper_is_present() {
    let root = scratch("fallback");
    write_model(&root, SpeechModel::Whisper);
    let chosen = chosen_from(None);
    let resolved = resolve(chosen, |m| present_in(&root, m)).expect("whisper loads");
    assert_eq!(resolved.model, SpeechModel::Whisper);
    assert!(resolved.fallback);
    assert_eq!(
        in_use_message(resolved.model, resolved.fallback),
        "Using Whisper small. The model you chose could not load, so the fallback is in use."
    );
}

#[test]
fn the_chosen_model_is_used_when_its_files_are_present() {
    let root = scratch("chosen");
    write_model(&root, SpeechModel::Parakeet);
    let resolved = resolve(chosen_from(None), |m| present_in(&root, m)).expect("parakeet loads");
    assert_eq!(resolved.model, SpeechModel::Parakeet);
    assert!(!resolved.fallback);
}

#[test]
fn no_files_means_no_model_and_the_message_says_so() {
    let root = scratch("none");
    assert_eq!(resolve(chosen_from(None), |m| present_in(&root, m)), None);
    assert!(no_model_message().contains("downloaded"));
    assert!(!no_model_message().chars().any(|c| c.is_ascii_digit()));
}
