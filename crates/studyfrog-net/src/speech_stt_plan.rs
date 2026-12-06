//! The two speech-to-text downloads the setup wizard offers (STORY-0321, DEC-0030, DEC-0034): the sherpa-onnx int8
//! exports of NVIDIA Parakeet TDT 0.6B v3 and OpenAI Whisper small. Sizes and digests are the Hugging Face LFS records.

use crate::model_plan::Plan;
use crate::speech_plan::{SpeechPlan, hf_file};

/// NVIDIA Parakeet TDT 0.6B v3, int8 sherpa-onnx export: encoder, decoder, joiner and tokens (DEC-0030).
/// The `tokens.txt` digest is checked against its git blob ID and the spike's extracted copy.
pub fn parakeet_plan() -> SpeechPlan {
    const REPO: &str = "csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8";
    SpeechPlan {
        folder: "speech/parakeet-tdt-0.6b-v3-int8",
        licence: "NVIDIA Parakeet TDT 0.6B v3: CC-BY-4.0. Attribute NVIDIA in any shipped build (ATTRIBUTIONS.md).",
        archive: false,
        plan: Plan {
            title: "Parakeet TDT v3 speech-to-text (int8)".to_string(),
            source_host: "huggingface.co".to_string(),
            files: vec![
                hf_file(
                    REPO,
                    "encoder.int8.onnx",
                    652_282_294,
                    "1afbe69c1ffdabee94755f42e4daf1d93549131a3da11356bda84fcef0f2c479",
                ),
                hf_file(
                    REPO,
                    "decoder.int8.onnx",
                    11_845_274,
                    "0222a86147299d4dee90edf95b6d13827edb42ad8b7c9cf0b2582f030937c0b5",
                ),
                hf_file(
                    REPO,
                    "joiner.int8.onnx",
                    6_355_277,
                    "cbd02f3696e9944970111fb439d9c3fd365a80374565f13f2b9c7007d253fc98",
                ),
                hf_file(
                    REPO,
                    "tokens.txt",
                    93_939,
                    "d58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d",
                ),
            ],
        },
    }
}

/// OpenAI Whisper small, int8 sherpa-onnx export: encoder, decoder and tokens (DEC-0034, not fp32).
/// The `small-tokens.txt` digest is checked against its git blob ID and the spike's extracted copy.
pub fn whisper_plan() -> SpeechPlan {
    const REPO: &str = "csukuangfj/sherpa-onnx-whisper-small";
    SpeechPlan {
        folder: "speech/whisper-small-int8",
        licence: "Whisper small: code MIT (OpenAI). The weights are Apache-2.0 on the model card; OpenAI's own \
                  statement on the weights is not yet recorded (ATTRIBUTIONS.md).",
        archive: false,
        plan: Plan {
            title: "Whisper small speech-to-text (int8)".to_string(),
            source_host: "huggingface.co".to_string(),
            files: vec![
                hf_file(
                    REPO,
                    "small-encoder.int8.onnx",
                    112_442_483,
                    "4cbe7b22fa9026b843b60a68640c747de05bafb1a11b57edc0e66c232d9f33a9",
                ),
                hf_file(
                    REPO,
                    "small-decoder.int8.onnx",
                    262_226_114,
                    "acad50b5c782696e91b55914cc5ab4f756f1532f76e22aa6fc615f39fb69a8ee",
                ),
                hf_file(
                    REPO,
                    "small-tokens.txt",
                    816_730,
                    "b34b360dbb493e781e479794586d661700670d65564001f23024971d1f2fa126",
                ),
            ],
        },
    }
}
