//! Where the read-aloud runtime and the English voice sit under the models folder (DEC-0041, DEC-0031). Pure: no file
//! is read except by `voice_state`, which only checks the four model files.

use std::path::{Path, PathBuf};

use crate::model::{ModelState, check_installed};
use crate::runner::SpeechPaths;
use crate::runtime_layout::{runtime_binary, runtime_dir, runtime_lib_dir};

/// The English voice's folder, relative to the models folder. The setup wizard's speech plan downloads into it.
pub const VOICE_FOLDER: &str = "speech/kokoro-en";

/// The name of the synthesis program in the runtime's `bin` folder.
pub const TTS_PROGRAM: &str = "sherpa-onnx-offline-tts";

/// The runner's paths for the release under `models_root`. `work_dir` is a private scratch folder, never the vault.
pub fn read_paths(models_root: &Path, work_dir: PathBuf, windows: bool) -> SpeechPaths {
    let runtime = runtime_dir(models_root);
    SpeechPaths {
        binary: runtime_binary(&runtime, TTS_PROGRAM, windows),
        lib_dir: runtime_lib_dir(&runtime),
        model_dir: models_root.join(VOICE_FOLDER),
        work_dir,
    }
}

/// Whether the English voice's four files are present under `models_root`.
pub fn voice_state(models_root: &Path) -> ModelState {
    check_installed(&models_root.join(VOICE_FOLDER))
}
