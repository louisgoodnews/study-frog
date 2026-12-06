//! The speech-to-text model the user chooses (STORY-0320, DEC-0035). Pure: no file access, no network.
//! Parakeet is recommended and pre-selected; Whisper small is the alternative and the fallback when the chosen model
//! cannot load. The fallback is never a silent switch: the caller reports the model in use.

/// A speech-to-text model the user can choose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeechModel {
    /// NVIDIA Parakeet TDT v3, int8. The recommended model.
    Parakeet,
    /// OpenAI Whisper small, int8. The alternative, and the fallback.
    Whisper,
}

/// The model pre-selected in the app (DEC-0035, point 1).
pub const RECOMMENDED: SpeechModel = SpeechModel::Parakeet;

/// The model used when the chosen model cannot load (DEC-0035, point 2).
pub const FALLBACK: SpeechModel = SpeechModel::Whisper;

/// The model in use after the fallback rule, and whether it differs from the chosen one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resolved {
    /// The model to run.
    pub model: SpeechModel,
    /// True when the chosen model could not load and the fallback is used instead.
    pub fallback: bool,
}

/// Picks the model to run. `loads` says whether a model's files are present and load.
///
/// The chosen model is used when it loads. Otherwise the fallback is used when it loads and is not the chosen
/// model. When neither loads, the result is `None` and the caller shows the no-model state.
pub fn resolve(chosen: SpeechModel, loads: impl Fn(SpeechModel) -> bool) -> Option<Resolved> {
    if loads(chosen) {
        return Some(Resolved {
            model: chosen,
            fallback: false,
        });
    }
    if chosen != FALLBACK && loads(FALLBACK) {
        return Some(Resolved {
            model: FALLBACK,
            fallback: true,
        });
    }
    None
}

/// The stable name a model is stored under in `app.toml`.
pub fn model_name(model: SpeechModel) -> &'static str {
    match model {
        SpeechModel::Parakeet => "parakeet-tdt-v3-int8",
        SpeechModel::Whisper => "whisper-small-int8",
    }
}

/// The model with this stored name, or `None` for an unknown name.
pub fn model_from_name(name: &str) -> Option<SpeechModel> {
    match name {
        "parakeet-tdt-v3-int8" => Some(SpeechModel::Parakeet),
        "whisper-small-int8" => Some(SpeechModel::Whisper),
        _ => None,
    }
}

/// The model the user chose: the stored name when it is known, else the recommended model (DEC-0035, point 1).
pub fn chosen_from(stored: Option<&str>) -> SpeechModel {
    stored.and_then(model_from_name).unwrap_or(RECOMMENDED)
}
