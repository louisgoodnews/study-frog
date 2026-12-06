//! The read-aloud paths (STORY-0272): the voice folder matches the wizard's speech plan, and the runtime and the work
//! folder are the ones the runner expects. Pure: no runtime runs.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

use studyfrog_net::speech_plan::kokoro_model_plan;
use studyfrog_speech::model::ModelState;
use studyfrog_speech::read_paths::{TTS_PROGRAM, VOICE_FOLDER, read_paths, voice_state};

#[test]
fn the_voice_folder_is_the_one_the_wizard_downloads_into() {
    assert_eq!(VOICE_FOLDER, kokoro_model_plan().folder);
}

#[test]
fn the_paths_point_at_the_release_under_the_models_folder() {
    let models = Path::new("models");
    let work = PathBuf::from("cache/read-aloud");
    let paths = read_paths(models, work.clone(), true);
    assert_eq!(
        paths.binary,
        models
            .join("speech")
            .join("sherpa-onnx")
            .join("bin")
            .join(format!("{TTS_PROGRAM}.exe"))
    );
    assert_eq!(
        paths.lib_dir,
        models.join("speech").join("sherpa-onnx").join("lib")
    );
    assert_eq!(paths.model_dir, models.join("speech").join("kokoro-en"));
    assert_eq!(paths.work_dir, work);
}

#[test]
fn the_unix_binary_has_no_exe_suffix() {
    let paths = read_paths(Path::new("m"), PathBuf::from("w"), false);
    assert!(paths.binary.ends_with(TTS_PROGRAM), "{:?}", paths.binary);
}

#[test]
fn an_empty_models_folder_reports_the_voice_missing() {
    let dir = std::env::temp_dir().join(format!("studyfrog-read-paths-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    assert!(matches!(voice_state(&dir), ModelState::Missing(_)));
    let _ = std::fs::remove_dir_all(&dir);
}
