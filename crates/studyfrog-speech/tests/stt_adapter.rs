//! STT adapter: the fallback path with stub files, and the failure values. No recognizer runs here: the stub binary
//! does not exist, so a run that reaches it fails with `Start`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use studyfrog_speech::choice::SpeechModel;
use studyfrog_speech::stt_args::Language;
use studyfrog_speech::stt_error::SttError;
use studyfrog_speech::stt_model::{SttPaths, files_present, model_dir, required_files};
use studyfrog_speech::stt_run::{choose, transcribe};

/// A fresh directory under the system temp dir, unique to this test process and name.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("studyfrog-stt-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Paths under `root`, with a binary that does not exist.
fn paths_at(root: &Path) -> SttPaths {
    SttPaths {
        binary: root.join("no-such-sherpa-onnx-offline"),
        lib_dir: root.join("lib"),
        models_root: root.join("models"),
    }
}

/// Creates every file a model needs as an empty stub.
fn stub_model(paths: &SttPaths, model: SpeechModel) {
    let dir = model_dir(paths, model);
    fs::create_dir_all(&dir).unwrap();
    for name in required_files(model) {
        File::create(dir.join(name)).unwrap();
    }
}

/// A stub recording, so the file check passes and the run is reached.
fn stub_wav(root: &Path) -> PathBuf {
    let wav = root.join("clip.wav");
    File::create(&wav).unwrap();
    wav
}

#[test]
fn no_model_is_a_value_not_a_panic() {
    let root = scratch("no-model");
    let paths = paths_at(&root);
    let result = transcribe(&paths, SpeechModel::Parakeet, Language::English, &root);
    assert!(matches!(result, Err(SttError::ModelMissing)));
}

#[test]
fn a_missing_recording_is_reported_by_name() {
    let root = scratch("no-audio");
    let paths = paths_at(&root);
    stub_model(&paths, SpeechModel::Whisper);
    let wav = root.join("absent.wav");
    let result = transcribe(&paths, SpeechModel::Whisper, Language::English, &wav);
    assert!(matches!(result, Err(SttError::AudioMissing(ref p)) if p.ends_with("absent.wav")));
}

#[test]
fn fallback_chooses_whisper_when_parakeet_files_are_missing() {
    let root = scratch("fallback");
    let paths = paths_at(&root);
    stub_model(&paths, SpeechModel::Whisper);
    assert!(!files_present(&paths, SpeechModel::Parakeet));
    assert!(files_present(&paths, SpeechModel::Whisper));
    let resolved = choose(&paths, SpeechModel::Parakeet).expect("the fallback loads");
    assert_eq!(resolved.model, SpeechModel::Whisper);
    assert!(resolved.fallback);
    let wav = stub_wav(&root);
    let result = transcribe(&paths, SpeechModel::Parakeet, Language::German, &wav);
    assert!(matches!(result, Err(SttError::Start(_))));
}

#[test]
fn a_missing_runtime_binary_is_a_start_error_not_a_panic() {
    let root = scratch("no-binary");
    let paths = paths_at(&root);
    stub_model(&paths, SpeechModel::Parakeet);
    let wav = stub_wav(&root);
    let result = transcribe(&paths, SpeechModel::Parakeet, Language::English, &wav);
    assert!(matches!(result, Err(SttError::Start(_))));
}
