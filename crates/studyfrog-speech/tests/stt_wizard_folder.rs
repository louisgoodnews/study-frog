//! The adapter finds a speech model the setup wizard downloaded (STORY-0322, STORY-0321): each file of the wizard's
//! plan is written into the folder the plan names, as the download leaves it, and the adapter's presence check must
//! then find the model.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use studyfrog_net::speech_plan::SpeechPlan;
use studyfrog_net::speech_stt_plan::{parakeet_plan, whisper_plan};
use studyfrog_speech::choice::SpeechModel;
use studyfrog_speech::stt_model::{SttPaths, files_present, model_dir, model_folder};

/// A fresh directory under the system temp dir, unique to this test process and name.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("studyfrog-wizard-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Writes every file of a wizard plan, by its plan name, into the folder the plan names under `models_root`.
fn write_download(models_root: &Path, offer: &SpeechPlan) {
    let dir = models_root.join(offer.folder);
    fs::create_dir_all(&dir).unwrap();
    for file in &offer.plan.files {
        File::create(dir.join(&file.name)).unwrap();
    }
}

/// Paths whose models root is the models folder the wizard downloads into.
fn paths_at(models_root: &Path) -> SttPaths {
    SttPaths {
        binary: models_root.join("no-such-sherpa-onnx-offline"),
        lib_dir: models_root.join("lib"),
        models_root: models_root.to_path_buf(),
    }
}

#[test]
fn the_adapter_reads_the_folders_the_wizard_downloads_into() {
    assert_eq!(model_folder(SpeechModel::Parakeet), parakeet_plan().folder);
    assert_eq!(model_folder(SpeechModel::Whisper), whisper_plan().folder);
}

#[test]
fn a_parakeet_download_is_found_by_the_presence_check() {
    let root = scratch("parakeet");
    let paths = paths_at(&root);
    assert!(!files_present(&paths, SpeechModel::Parakeet));
    write_download(&root, &parakeet_plan());
    assert!(files_present(&paths, SpeechModel::Parakeet));
    assert_eq!(
        model_dir(&paths, SpeechModel::Parakeet),
        root.join(parakeet_plan().folder)
    );
}

#[test]
fn a_whisper_download_is_found_by_the_presence_check() {
    let root = scratch("whisper");
    let paths = paths_at(&root);
    write_download(&root, &whisper_plan());
    assert!(files_present(&paths, SpeechModel::Whisper));
    assert!(!files_present(&paths, SpeechModel::Parakeet));
}
