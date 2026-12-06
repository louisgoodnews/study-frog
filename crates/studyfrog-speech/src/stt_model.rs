//! Where the speech-to-text model files live, and which files each model needs (DEC-0034, DEC-0035).
//! Each model has its own folder under the models root, the folder the setup wizard downloads it into (STORY-0321).
//! Only presence is checked here; sizes and hashes are the download step's check (STORY-0321).

use std::path::{Path, PathBuf};

use crate::choice::SpeechModel;

/// Parakeet TDT v3 int8 encoder, as the sherpa-onnx export names it.
pub const PARAKEET_ENCODER: &str = "encoder.int8.onnx";
/// Parakeet TDT v3 int8 decoder.
pub const PARAKEET_DECODER: &str = "decoder.int8.onnx";
/// Parakeet TDT v3 int8 joiner.
pub const PARAKEET_JOINER: &str = "joiner.int8.onnx";
/// Token table of the Parakeet export.
pub const PARAKEET_TOKENS: &str = "tokens.txt";
/// Whisper small int8 encoder (DEC-0034).
pub const WHISPER_ENCODER: &str = "small-encoder.int8.onnx";
/// Whisper small int8 decoder (DEC-0034).
pub const WHISPER_DECODER: &str = "small-decoder.int8.onnx";
/// Token table of the Whisper small export.
pub const WHISPER_TOKENS: &str = "small-tokens.txt";

/// The files of the Parakeet model, by name.
const PARAKEET_FILES: [&str; 4] = [
    PARAKEET_ENCODER,
    PARAKEET_DECODER,
    PARAKEET_JOINER,
    PARAKEET_TOKENS,
];
/// The files of the Whisper model, by name.
const WHISPER_FILES: [&str; 3] = [WHISPER_ENCODER, WHISPER_DECODER, WHISPER_TOKENS];

/// Where the speech-to-text adapter finds its runtime and its models. Set by the application.
#[derive(Debug, Clone)]
pub struct SttPaths {
    /// `bin/sherpa-onnx-offline` (or `.exe`) of the official sherpa-onnx release.
    pub binary: PathBuf,
    /// `lib/` of the same release, put on the library path for the run (`lib_path`: `PATH` on Windows).
    pub lib_dir: PathBuf,
    /// The models folder the setup wizard downloads into. Each model sits in the folder [`model_folder`] names.
    pub models_root: PathBuf,
}

/// The folder, relative to the models root, that holds one model's files. These are the folders the setup
/// wizard's speech downloads land in (`studyfrog_net::speech_stt_plan`), so a download is found here.
pub fn model_folder(model: SpeechModel) -> &'static str {
    match model {
        SpeechModel::Parakeet => "speech/parakeet-tdt-0.6b-v3-int8",
        SpeechModel::Whisper => "speech/whisper-small-int8",
    }
}

/// The directory that holds one model's files.
pub fn model_dir(paths: &SttPaths, model: SpeechModel) -> PathBuf {
    paths.models_root.join(model_folder(model))
}

/// The file names a model needs, as they are in its directory.
pub fn required_files(model: SpeechModel) -> &'static [&'static str] {
    match model {
        SpeechModel::Parakeet => &PARAKEET_FILES,
        SpeechModel::Whisper => &WHISPER_FILES,
    }
}

/// Whether every file a model needs is present under `models_root`. Existence only: an empty stub passes, by design.
pub fn present_in(models_root: &Path, model: SpeechModel) -> bool {
    let dir = models_root.join(model_folder(model));
    required_files(model)
        .iter()
        .all(|name| dir.join(name).is_file())
}

/// Whether every file a model needs is present. Existence only: an empty stub passes, by design.
pub fn files_present(paths: &SttPaths, model: SpeechModel) -> bool {
    present_in(&paths.models_root, model)
}
