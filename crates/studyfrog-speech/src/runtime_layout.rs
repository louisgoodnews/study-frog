//! Where the sherpa-onnx runtime sits under the models folder, and the paths the adapters run it from (STORY-0325,
//! DEC-0041). Pure: no file is read here. The folder is the one `studyfrog_net::speech_runtime_plan` unpacks into.

use std::path::{Path, PathBuf};

use crate::stt_model::SttPaths;

/// The runtime's folder, relative to the models folder (DEC-0041).
pub const RUNTIME_FOLDER: &str = "speech/sherpa-onnx";

/// The runtime's folder under `models_root`.
pub fn runtime_dir(models_root: &Path) -> PathBuf {
    models_root.join(RUNTIME_FOLDER)
}

/// The program `name` (for example `sherpa-onnx-offline`) in the runtime's `bin` folder. `.exe` is added on Windows.
pub fn runtime_binary(runtime_dir: &Path, name: &str, windows: bool) -> PathBuf {
    let file = if windows {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    runtime_dir.join("bin").join(file)
}

/// The runtime's `lib` folder, which holds its shared libraries (see `lib_path` for how it is searched).
pub fn runtime_lib_dir(runtime_dir: &Path) -> PathBuf {
    runtime_dir.join("lib")
}

/// The speech-to-text paths for the runtime under `models_root`: `sherpa-onnx-offline` and its `lib` folder.
pub fn stt_paths_at(models_root: &Path, windows: bool) -> SttPaths {
    let dir = runtime_dir(models_root);
    SttPaths {
        binary: runtime_binary(&dir, "sherpa-onnx-offline", windows),
        lib_dir: runtime_lib_dir(&dir),
        models_root: models_root.to_path_buf(),
    }
}
