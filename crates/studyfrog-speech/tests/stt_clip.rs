//! STT on a real short clip. It runs only when the runtime, the model files and a clip are present; otherwise it
//! logs why it is skipped and passes. The three paths come from the environment, so no path is kept in the repository:
//! `STUDYFROG_STT_BIN` (sherpa-onnx-offline), `STUDYFROG_STT_MODELS` (the models root), `STUDYFROG_STT_CLIP` (a WAV).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use studyfrog_speech::choice::SpeechModel;
use studyfrog_speech::stt_args::Language;
use studyfrog_speech::stt_model::{SttPaths, files_present};
use studyfrog_speech::stt_run::transcribe;

/// Reads one environment variable as a path, or logs that the clip test is skipped and returns `None`.
fn path_from_env(name: &str) -> Option<PathBuf> {
    match std::env::var_os(name) {
        Some(value) => Some(PathBuf::from(value)),
        None => {
            eprintln!("skipped: {name} is not set, so the speech-to-text clip test does not run");
            None
        }
    }
}

#[test]
fn a_short_clip_is_transcribed_when_the_files_are_present() {
    let (Some(binary), Some(models_root), Some(clip)) = (
        path_from_env("STUDYFROG_STT_BIN"),
        path_from_env("STUDYFROG_STT_MODELS"),
        path_from_env("STUDYFROG_STT_CLIP"),
    ) else {
        return;
    };
    let lib_dir = binary.parent().map(PathBuf::from).unwrap_or_default();
    let paths = SttPaths {
        binary,
        lib_dir,
        models_root,
    };
    if !files_present(&paths, SpeechModel::Whisper) && !files_present(&paths, SpeechModel::Parakeet)
    {
        eprintln!("skipped: no speech-to-text model files are present under the models root");
        return;
    }
    if !clip.is_file() {
        eprintln!("skipped: the clip {} is not a file", clip.display());
        return;
    }
    let transcript = transcribe(&paths, SpeechModel::Parakeet, Language::English, &clip)
        .expect("the clip transcribes with the chosen model or its fallback");
    assert!(
        !transcript.text.is_empty(),
        "a clip with speech gives some text"
    );
    eprintln!(
        "speech-to-text clip ran with {:?} (fallback: {})",
        transcript.model, transcript.fallback
    );
}
