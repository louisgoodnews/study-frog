//! The speech-to-text side of push-to-talk (STORY-0324): runs the adapter with the chosen model and the language.

use std::path::Path;

use crate::choice::SpeechModel;
use crate::ptt_perform::Transcriber;
use crate::stt_args::Language;
use crate::stt_fault::{SttFault, fault_of};
use crate::stt_model::SttPaths;
use crate::stt_run::Transcript;

/// Transcribes through the adapter with the chosen model, or the fallback when it cannot load (DEC-0035).
pub struct SttTranscriber {
    /// Where the recognizer binary, its libraries and the models are.
    pub paths: SttPaths,
    /// The model the user chose.
    pub chosen: SpeechModel,
    /// The language for Whisper. Parakeet detects the language itself.
    pub language: Language,
}

impl Transcriber for SttTranscriber {
    fn transcribe(&mut self, wav: &Path) -> Result<Transcript, SttFault> {
        crate::stt_run::transcribe(&self.paths, self.chosen, self.language, wav)
            .map_err(|e| fault_of(&e))
    }
}
