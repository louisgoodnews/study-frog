//! The sherpa-onnx runtime download the setup wizard offers on Windows (STORY-0325, ADR 0016, DEC-0041). One `.tar.bz2`
//! archive from the official v2.0.3 release: the executables and DLLs the speech adapters run. Size and digest are the
//! GitHub release asset record (the release API's `size` and `digest` fields for tag `v2.0.3`).

use crate::model_plan::{Plan, PlanFile};
use crate::speech_plan::SpeechPlan;

/// The sherpa-onnx v2.0.3 Windows x64 shared-library archive (`MD-Release`, with TTS). The archive's one top folder is
/// removed when it is unpacked, so the runtime sits at `speech/sherpa-onnx/bin` and `.../lib` (DEC-0041).
pub fn sherpa_runtime_plan() -> SpeechPlan {
    const NAME: &str = "sherpa-onnx-v2.0.3-win-x64-shared-MD-Release.tar.bz2";
    SpeechPlan {
        folder: "speech/sherpa-onnx",
        licence: "sherpa-onnx: Apache-2.0 (k2-fsa). The Apache notice is in ATTRIBUTIONS.md. The archive's extracted \
                  size is 80,342,310 bytes (measured 2026-12-06).",
        archive: true,
        plan: Plan {
            title: "sherpa-onnx v2.0.3 runtime (Windows x64, shared MD Release)".to_string(),
            source_host: "github.com".to_string(),
            files: vec![PlanFile {
                name: NAME.to_string(),
                url: format!(
                    "https://github.com/k2-fsa/sherpa-onnx/releases/download/v2.0.3/{NAME}"
                ),
                expected_bytes: 27_162_680,
                sha256: "dd1eea0b1f88733aefebd8397412b7f17d00fa1d44140f4c69d11f060c0156d5"
                    .to_string(),
            }],
        },
    }
}
