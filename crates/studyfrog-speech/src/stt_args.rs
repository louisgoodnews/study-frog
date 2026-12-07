//! The argument list for one sherpa-onnx offline recognition run (DEC-0035, ADR 0016). Pure: no process starts here.
//! Parakeet detects the language itself. Whisper takes a language code, and only German and English are passed,
//! because both models the app ships support them.

use std::path::Path;

use crate::choice::SpeechModel;
use crate::stt_model::{
    PARAKEET_DECODER, PARAKEET_ENCODER, PARAKEET_JOINER, PARAKEET_TOKENS, WHISPER_DECODER,
    WHISPER_ENCODER, WHISPER_TOKENS,
};

/// Threads given to the recognizer. The spike measured with 4 (DEC-0030).
pub const NUM_THREADS: u32 = 4;

/// A language the user can dictate in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// German, code `de`.
    German,
    /// English, code `en`.
    English,
}

/// The code Whisper takes for a language.
pub fn whisper_code(language: Language) -> &'static str {
    match language {
        Language::German => "de",
        Language::English => "en",
    }
}

/// The language of a card's `language` front-matter value: German when it names German (`de`, `de-DE`, `de_AT`,
/// `German`, in any case), otherwise English. An unset value is English, the app's default dictation language.
pub fn language_of(tag: Option<&str>) -> Language {
    let value = tag.unwrap_or("").trim().to_ascii_lowercase();
    let german =
        value == "de" || value == "german" || value.starts_with("de-") || value.starts_with("de_");
    if german {
        Language::German
    } else {
        Language::English
    }
}

/// Builds the arguments for one run over `wav`, with the model's files in `dir`. The wav path is the last argument.
/// No shell is involved, so the paths are passed as they are.
pub fn build_args(model: SpeechModel, dir: &Path, language: Language, wav: &Path) -> Vec<String> {
    let file = |name: &str| dir.join(name).display().to_string();
    let mut args = match model {
        SpeechModel::Parakeet => vec![
            format!("--encoder={}", file(PARAKEET_ENCODER)),
            format!("--decoder={}", file(PARAKEET_DECODER)),
            format!("--joiner={}", file(PARAKEET_JOINER)),
            format!("--tokens={}", file(PARAKEET_TOKENS)),
            "--model-type=nemo_transducer".to_string(),
        ],
        SpeechModel::Whisper => vec![
            format!("--whisper-encoder={}", file(WHISPER_ENCODER)),
            format!("--whisper-decoder={}", file(WHISPER_DECODER)),
            format!("--tokens={}", file(WHISPER_TOKENS)),
            "--whisper-task=transcribe".to_string(),
            format!("--whisper-language={}", whisper_code(language)),
        ],
    };
    args.push(format!("--num-threads={NUM_THREADS}"));
    args.push(wav.display().to_string());
    args
}
