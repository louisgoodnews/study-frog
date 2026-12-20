//! The model a recogniser needs: its folder, the files it must hold, and the SHA-256 the owner approved.
//! Nothing is downloaded here; a download needs the owner's click (DEC-0090).

use std::path::PathBuf;

/// The files of the TrOCR layout (a Hugging Face vision encoder-decoder): configuration, tokenizer and weights.
pub const TROCR_FILES: [&str; 3] = ["config.json", "tokenizer.json", "model.safetensors"];

/// The weights file whose SHA-256 is checked before the model is used.
pub const WEIGHTS_FILE: &str = "model.safetensors";

/// Where the model is, and the hash the owner approved. `sha256` is `None` until the owner approves a hash;
/// without it no model is run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSpec {
    /// The folder that holds the files in [`TROCR_FILES`].
    pub dir: PathBuf,
    /// The approved SHA-256 of the weights file, in lower-case hex.
    pub sha256: Option<String>,
}
