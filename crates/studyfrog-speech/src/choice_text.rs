//! The chooser text for the speech-to-text models (DEC-0035, table of advantages and disadvantages).
//! No Parakeet memory figure is shown until it is measured on Windows, and no latency budget is stated.

use crate::choice::SpeechModel;

/// One option in the chooser: the model and the facts the user weighs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChoiceRow {
    /// The model this row describes.
    pub model: SpeechModel,
    /// The option's heading, with the recommendation marked.
    pub title: &'static str,
    /// Time to answer, for 10 seconds of speech.
    pub answer_time: &'static str,
    /// Size of the model download.
    pub download: &'static str,
    /// Accuracy on the test clips, with the caveat that the sample is small.
    pub accuracy: &'static str,
    /// Memory use, or that it is not yet measured.
    pub memory: &'static str,
    /// The licence duty the shipped app carries.
    pub licence: &'static str,
}

/// The two options, recommended first.
pub const CHOOSER_ROWS: [ChoiceRow; 2] = [
    ChoiceRow {
        model: SpeechModel::Parakeet,
        title: "Parakeet TDT v3 (recommended)",
        answer_time: "About 1 to 2 seconds",
        download: "About 671 MB",
        accuracy: "Equal to Whisper within this sample (German 4 errors, English 8 errors in about 6 clips). \
                   The sample is too small to tell them apart.",
        memory: "Not yet measured on Windows",
        licence: "Attribution to NVIDIA is shown in the app (CC-BY-4.0)",
    },
    ChoiceRow {
        model: SpeechModel::Whisper,
        title: "Whisper small (alternative)",
        answer_time: "About 5 seconds",
        download: "About 375 MB",
        accuracy: "Equal to Parakeet within this sample (German 3 errors, English 9 errors in about 6 clips). \
                   The sample is too small to tell them apart.",
        memory: "About 0.96 GB on Windows, measured another way, so not comparable with Parakeet",
        licence: "MIT code; the attribution notice is shown in the app",
    },
];

/// The row for a model.
pub fn row_for(model: SpeechModel) -> &'static ChoiceRow {
    match model {
        SpeechModel::Parakeet => &CHOOSER_ROWS[0],
        SpeechModel::Whisper => &CHOOSER_ROWS[1],
    }
}

/// The plain name of a model, without the recommendation mark.
pub fn plain_name(model: SpeechModel) -> &'static str {
    match model {
        SpeechModel::Parakeet => "Parakeet TDT v3",
        SpeechModel::Whisper => "Whisper small",
    }
}

/// The line that names the model in use. When it is the fallback, the line says why.
pub fn in_use_message(model: SpeechModel, fallback: bool) -> String {
    let name = plain_name(model);
    if fallback {
        format!("Using {name}. The model you chose could not load, so the fallback is in use.")
    } else {
        format!("Using {name}.")
    }
}

/// The line shown when neither model's files are present: the user must download one first.
pub fn no_model_message() -> &'static str {
    "No speech model is downloaded yet. Download one in the setup, then it is used here."
}

/// Catalogue keys of one model option in the chooser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChoiceKeys {
    /// The model this key set describes.
    pub model: SpeechModel,
    /// The plain model name key (`speech-choice-*-name`).
    pub name: &'static str,
    /// The option heading key (`speech-choice-*-title`).
    pub title: &'static str,
    /// The 10-second answer time key (`speech-choice-*-answer-time`).
    pub answer_time: &'static str,
    /// The download size key (`speech-choice-*-download`).
    pub download: &'static str,
    /// The accuracy summary key (`speech-choice-*-accuracy`).
    pub accuracy: &'static str,
    /// The memory use key (`speech-choice-*-memory`).
    pub memory: &'static str,
    /// The licence duty key (`speech-choice-*-licence`).
    pub licence: &'static str,
}

/// The catalogue key sets for both options, recommended first.
pub const CHOOSER_KEYS: [ChoiceKeys; 2] = [
    ChoiceKeys {
        model: SpeechModel::Parakeet,
        name: "speech-choice-parakeet-name",
        title: "speech-choice-parakeet-title",
        answer_time: "speech-choice-parakeet-answer-time",
        download: "speech-choice-parakeet-download",
        accuracy: "speech-choice-parakeet-accuracy",
        memory: "speech-choice-parakeet-memory",
        licence: "speech-choice-parakeet-licence",
    },
    ChoiceKeys {
        model: SpeechModel::Whisper,
        name: "speech-choice-whisper-name",
        title: "speech-choice-whisper-title",
        answer_time: "speech-choice-whisper-answer-time",
        download: "speech-choice-whisper-download",
        accuracy: "speech-choice-whisper-accuracy",
        memory: "speech-choice-whisper-memory",
        licence: "speech-choice-whisper-licence",
    },
];

/// The catalogue key set for a model.
pub fn keys_for(model: SpeechModel) -> &'static ChoiceKeys {
    match model {
        SpeechModel::Parakeet => &CHOOSER_KEYS[0],
        SpeechModel::Whisper => &CHOOSER_KEYS[1],
    }
}

/// The catalogue key of the plain name of `model`.
pub fn name_key(model: SpeechModel) -> &'static str {
    keys_for(model).name
}

/// The catalogue key for the status line naming the model in use.
pub fn in_use_key(fallback: bool) -> &'static str {
    if fallback {
        "speech-in-use-fallback"
    } else {
        "speech-in-use"
    }
}

/// The catalogue key shown when neither model's files are present.
pub fn no_model_key() -> &'static str {
    "speech-no-model"
}
