//! Runs the sherpa-onnx release binary `sherpa-onnx-offline-tts` for one text and returns its samples.
//! The runtime writes a WAV file; that file is read into memory and deleted before this returns, on every path.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::lib_path::set_library_path;
use crate::model::{self, ModelState, SPEAKER_ID};
use crate::runtime_failure::{check_binary, exit_reason, start_reason};
use crate::wav::{self, Clip};

/// Where the runtime and the voice model are. Set by the application from its settings and the wizard.
#[derive(Debug, Clone)]
pub struct SpeechPaths {
    /// `bin/sherpa-onnx-offline-tts` of the official release.
    pub binary: PathBuf,
    /// `lib/` of the same release, put on the library path for the run (`lib_path`: `PATH` on Windows).
    pub lib_dir: PathBuf,
    /// Directory holding the four files of [`model::MODEL_FILES`].
    pub model_dir: PathBuf,
    /// A private scratch directory inside the app's cache. Never the vault, never the repository.
    pub work_dir: PathBuf,
}

#[derive(Debug)]
/// Why a read failed.
pub enum SpeechError {
    /// The voice model is not installed; the caller shows the no-model state, not an error dialog.
    ModelMissing(String),
    /// The text cannot be passed to the runtime safely (empty, or starting with `-`, which the runtime reads as a flag).
    BadText,
    /// The runtime exited with an error; the tail of its stderr is kept.
    Runtime(String),
    /// The runtime wrote a file that is not the expected WAV.
    Wav(wav::WavError),
    /// A file or process operation failed.
    Io(io::Error),
}

impl From<io::Error> for SpeechError {
    fn from(e: io::Error) -> Self {
        SpeechError::Io(e)
    }
}

/// A counter that gives each speech run a unique number.
static COUNTER: AtomicU64 = AtomicU64::new(0);

/// A name for one run's WAV file in the work directory. Unique within the process and across runs.
fn scratch_name() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("read-{}-{nanos}-{n}.wav", std::process::id())
}

/// Builds the argument list for one run. The text is the last argument; no shell is involved.
pub fn build_args(paths: &SpeechPaths, text: &str, wav: &Path) -> Vec<String> {
    let dir = &paths.model_dir;
    vec![
        format!("--kokoro-model={}", dir.join("model.onnx").display()),
        format!("--kokoro-voices={}", dir.join("voices.bin").display()),
        format!("--kokoro-tokens={}", dir.join("tokens.txt").display()),
        format!(
            "--kokoro-lexicon={}",
            dir.join("lexicon-us-en.txt").display()
        ),
        format!("--sid={SPEAKER_ID}"),
        "--num-threads=4".to_string(),
        format!("--output-filename={}", wav.display()),
        text.to_string(),
    ]
}

/// Synthesises `text` and returns the decoded clip. Leaves no file behind: the WAV is removed before returning.
pub fn synthesise(paths: &SpeechPaths, text: &str) -> Result<Clip, SpeechError> {
    let text = text.trim();
    if text.is_empty() || text.starts_with('-') {
        return Err(SpeechError::BadText);
    }
    if let ModelState::Missing(name) = model::check_installed(&paths.model_dir) {
        return Err(SpeechError::ModelMissing(name));
    }
    fs::create_dir_all(&paths.work_dir)?;
    let wav_path = paths.work_dir.join(scratch_name());
    let result = run_and_read(paths, text, &wav_path);
    // Delete on every path, including a failed run that may have written nothing.
    let _ = fs::remove_file(&wav_path);
    result
}

/// Runs the speech command to a WAV file and reads the clip it produced.
fn run_and_read(paths: &SpeechPaths, text: &str, wav_path: &Path) -> Result<Clip, SpeechError> {
    let windows = cfg!(windows);
    check_binary(&paths.binary).map_err(|e| SpeechError::Runtime(start_reason(&e, windows)))?;
    let mut cmd = Command::new(&paths.binary);
    cmd.args(build_args(paths, text, wav_path));
    set_library_path(&mut cmd, &paths.binary, &paths.lib_dir);
    let output = cmd
        .output()
        .map_err(|e| SpeechError::Runtime(start_reason(&e, windows)))?;
    if !output.status.success() {
        return Err(SpeechError::Runtime(exit_reason(
            output.status.code(),
            &output.stderr,
        )));
    }
    let bytes = fs::read(wav_path)?;
    wav::parse(&bytes).map_err(SpeechError::Wav)
}
