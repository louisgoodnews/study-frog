//! The pinned English voice: Kokoro-82M v1.0 as the sherpa-onnx export, voice `af_heart` (speaker 3).
//! The file list, sizes and hashes are those of `docs/benchmarks/kokoro-en-spike-2026-12-02/results.md`, section 1.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// Speaker id of `af_heart` in the sherpa-onnx v1.0 Kokoro speaker table.
pub const SPEAKER_ID: u32 = 3;

/// One file of the voice model: its name in the model directory, its size when recorded, and its SHA-256.
pub struct ModelFile {
    /// The file name in the model directory.
    pub name: &'static str,
    /// The recorded size in bytes, when the spike recorded it.
    pub size: Option<u64>,
    /// The SHA-256 of the file as lowercase hex.
    pub sha256: &'static str,
}

/// The four files of the Kokoro English voice, as extracted from `kokoro-multi-lang-v1_0.tar.bz2`.
pub const MODEL_FILES: [ModelFile; 4] = [
    ModelFile {
        name: "model.onnx",
        size: Some(325_560_556),
        sha256: "b40f62b166ac8164b0627ef48a0b358eda0985e272fb03ef5252e7206305da11",
    },
    ModelFile {
        name: "voices.bin",
        size: Some(28_200_960),
        sha256: "1c5a5b983d3d50d8586d437a51f3faa2da7919ce76a013c081e65671a3447c29",
    },
    ModelFile {
        name: "tokens.txt",
        size: None,
        sha256: "6ebb6bb288f20f3ae8d004d3c2ca27697da27c037d75e81a60e2a6a663f95425",
    },
    ModelFile {
        name: "lexicon-us-en.txt",
        size: None,
        sha256: "7daaab53a181be9885b853a8582bf1838186317e5dadacbcef9c426d6fa0da14",
    },
];

/// Whether the voice model is present in a directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelState {
    /// Every file exists and the recorded sizes match. Hashes are checked at install time, not on every read.
    Installed,
    /// The first file that is missing or has the wrong size, by name.
    Missing(String),
}

/// Checks the presence and recorded sizes of the four files. Cheap enough to run before every read.
pub fn check_installed(dir: &Path) -> ModelState {
    for file in &MODEL_FILES {
        let path = dir.join(file.name);
        let meta = match fs::metadata(&path) {
            Ok(m) if m.is_file() => m,
            _ => return ModelState::Missing(file.name.to_string()),
        };
        if file.size.is_some_and(|size| size != meta.len()) {
            return ModelState::Missing(file.name.to_string());
        }
    }
    ModelState::Installed
}

/// The SHA-256 of a file as lowercase hex. Used at install time to verify each file against [`MODEL_FILES`].
pub fn sha256_of(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Full verification of an installed model directory against the recorded hashes.
pub fn verify_hashes(dir: &Path) -> io::Result<Result<(), String>> {
    for file in &MODEL_FILES {
        let path: PathBuf = dir.join(file.name);
        if sha256_of(&path)? != file.sha256 {
            return Ok(Err(file.name.to_string()));
        }
    }
    Ok(Ok(()))
}
