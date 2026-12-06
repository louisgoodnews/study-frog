//! Runtime paths per platform (STORY-0325, DEC-0041): the program sits in `bin` with `.exe` on Windows only, the
//! libraries in `lib`, both under the runtime folder of the models root. Pure, so it runs on both platforms.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;

use studyfrog_speech::runtime_layout::{
    RUNTIME_FOLDER, runtime_binary, runtime_dir, runtime_lib_dir, stt_paths_at,
};

#[test]
fn runtime_folder_is_under_the_speech_folder() {
    assert_eq!(RUNTIME_FOLDER, "speech/sherpa-onnx");
    let dir = runtime_dir(Path::new("models"));
    assert_eq!(dir, Path::new("models").join("speech").join("sherpa-onnx"));
}

#[test]
fn windows_program_is_in_bin_with_exe_suffix() {
    let dir = Path::new("models/rt");
    let program = runtime_binary(dir, "sherpa-onnx-offline", true);
    assert_eq!(program, dir.join("bin").join("sherpa-onnx-offline.exe"));
}

#[test]
fn linux_program_is_in_bin_without_suffix() {
    let dir = Path::new("models/rt");
    let program = runtime_binary(dir, "sherpa-onnx-offline", false);
    assert_eq!(program, dir.join("bin").join("sherpa-onnx-offline"));
}

#[test]
fn libraries_are_in_lib_on_both_platforms() {
    assert_eq!(
        runtime_lib_dir(Path::new("rt")),
        Path::new("rt").join("lib")
    );
}

#[test]
fn stt_paths_point_at_the_runtime_and_keep_the_models_root() {
    let root = Path::new("models");
    for windows in [true, false] {
        let paths = stt_paths_at(root, windows);
        let dir = runtime_dir(root);
        assert_eq!(paths.models_root, root);
        assert_eq!(paths.lib_dir, dir.join("lib"));
        assert_eq!(
            paths.binary,
            runtime_binary(&dir, "sherpa-onnx-offline", windows)
        );
    }
}
