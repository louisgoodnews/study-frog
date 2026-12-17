//! The speech model downloads the setup wizard offers (STORY-0321): the plans, the folder each lands in and its licence
//! notice. Only the models that are verified stay here; Piper is not offered (DEC-0033). Pure data, no I/O.

use crate::model_plan::{Plan, PlanFile};
use crate::speech_runtime_plan::sherpa_runtime_plan;
use crate::speech_stt_plan::{parakeet_plan, whisper_plan};

/// One optional speech download: the folder under the models folder, the plan, and the licence shown before the click.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeechPlan {
    /// Folder under the models folder, relative to it (for example `speech/whisper-small-int8`).
    pub folder: &'static str,
    /// The licence and attribution notice shown before the download (ATTRIBUTIONS.md).
    pub licence: &'static str,
    /// The files, sources, sizes and digests.
    pub plan: Plan,
    /// True when the plan's one file is a `.tar.bz2` archive, unpacked into `folder` after its digest check (DEC-0041).
    pub archive: bool,
}

/// The speech downloads in the order the wizard lists them: Parakeet, Whisper small, then Kokoro with `voices.bin`.
/// On Windows and Linux the sherpa-onnx runtime follows (DEC-0041); the runtime archive is not offered on other systems.
pub fn speech_offers() -> Vec<SpeechPlan> {
    let mut offers = vec![parakeet_plan(), whisper_plan(), kokoro_model_plan()];
    if cfg!(any(windows, target_os = "linux")) {
        offers.push(sherpa_runtime_plan());
    }
    offers
}

/// One file of a Hugging Face repository, served at its `main` branch under its own name. The digest is the
/// Hugging Face LFS record's SHA-256, or the git blob check for files that are not LFS objects (DEC-0030).
pub(crate) fn hf_file(repo: &str, name: &str, expected_bytes: u64, sha256: &str) -> PlanFile {
    PlanFile {
        name: name.to_string(),
        url: format!("https://huggingface.co/{repo}/resolve/main/{name}"),
        expected_bytes,
        sha256: sha256.to_string(),
    }
}

/// The Kokoro English voice: `model.onnx`, `voices.bin`, `tokens.txt` and `lexicon-us-en.txt` from the sherpa-onnx
/// export, the four files the loader in `studyfrog-speech` reads. The `espeak-ng-data` folder is not in this plan
/// (DEC-0031). Sizes and digests match the Hugging Face LFS records and the spike's extracted copy.
pub fn kokoro_model_plan() -> SpeechPlan {
    const REPO: &str = "csukuangfj/kokoro-multi-lang-v1_0";
    SpeechPlan {
        folder: "speech/kokoro-en",
        licence: "Kokoro-82M: Apache-2.0 (hexgrad). Its espeak-ng-data is not in this download. The data's own \
                  licence is not stated upstream; the eSpeak-ng program is GPL-3.0 or later (DEC-0031).",
        archive: false,
        plan: Plan {
            title: "Kokoro English voice (model and voices.bin)".to_string(),
            source_host: "huggingface.co".to_string(),
            files: vec![
                hf_file(
                    REPO,
                    "model.onnx",
                    325_560_556,
                    "b40f62b166ac8164b0627ef48a0b358eda0985e272fb03ef5252e7206305da11",
                ),
                hf_file(
                    REPO,
                    "voices.bin",
                    28_200_960,
                    "1c5a5b983d3d50d8586d437a51f3faa2da7919ce76a013c081e65671a3447c29",
                ),
                hf_file(
                    REPO,
                    "tokens.txt",
                    687,
                    "6ebb6bb288f20f3ae8d004d3c2ca27697da27c037d75e81a60e2a6a663f95425",
                ),
                hf_file(
                    REPO,
                    "lexicon-us-en.txt",
                    5_956_885,
                    "7daaab53a181be9885b853a8582bf1838186317e5dadacbcef9c426d6fa0da14",
                ),
            ],
        },
    }
}
