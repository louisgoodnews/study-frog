//! Transcribes one recording with the chosen model, or the fallback when the chosen one cannot load (DEC-0035).
//! The recognizer runs as a child process, as the read-aloud runner does (ADR 0016). This module writes no file.
//! It blocks until the recognizer exits, so the caller runs it off the UI thread (see `stt_background`).

use std::path::Path;
use std::process::Command;

use crate::choice::{Resolved, SpeechModel, resolve};
use crate::lib_path::set_library_path;
use crate::runtime_failure::{check_binary, first_line};
use crate::stt_args::{Language, build_args};
use crate::stt_error::SttError;
use crate::stt_model::{SttPaths, files_present, model_dir};
use crate::stt_parse::parse_text;

/// The outcome of one transcription.
pub type SttResult = Result<Transcript, SttError>;

/// A finished transcription and the model that produced it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transcript {
    /// The recognised text, trimmed.
    pub text: String,
    /// The model that ran. It differs from the chosen model only when the fallback applied.
    pub model: SpeechModel,
    /// True when the chosen model could not load and the fallback ran instead. Never a silent switch.
    pub fallback: bool,
}

/// The model that will run: the chosen one when its files are present, else the fallback. `None` when neither is.
pub fn choose(paths: &SttPaths, chosen: SpeechModel) -> Option<Resolved> {
    resolve(chosen, |model| files_present(paths, model))
}

/// Transcribes the WAV file at `wav` in `language`, with the chosen model or its fallback.
pub fn transcribe(
    paths: &SttPaths,
    chosen: SpeechModel,
    language: Language,
    wav: &Path,
) -> SttResult {
    let resolved = choose(paths, chosen).ok_or(SttError::ModelMissing)?;
    if !wav.is_file() {
        return Err(SttError::AudioMissing(wav.display().to_string()));
    }
    check_binary(&paths.binary).map_err(SttError::Start)?;
    let args = build_args(
        resolved.model,
        &model_dir(paths, resolved.model),
        language,
        wav,
    );
    let mut cmd = Command::new(&paths.binary);
    cmd.args(args);
    set_library_path(&mut cmd, &paths.binary, &paths.lib_dir);
    let output = cmd.output().map_err(SttError::Start)?;
    if !output.status.success() {
        return Err(SttError::Runtime {
            code: output.status.code(),
            line: first_line(&output.stderr),
        });
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let text = parse_text(&stdout).ok_or(SttError::NoTranscript)?;
    Ok(Transcript {
        text,
        model: resolved.model,
        fallback: resolved.fallback,
    })
}
