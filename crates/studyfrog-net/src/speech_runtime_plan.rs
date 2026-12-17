//! The sherpa-onnx runtime download the setup wizard offers on Windows and Linux (STORY-0325, ADR 0016, DEC-0041). One
//! `.tar.bz2` archive from the official v2.0.3 release: the executables and shared libraries the speech adapters run.
//! Size and digest are the GitHub release asset record (the release API's `size` and `digest` fields for tag `v2.0.3`).

use crate::model_plan::{Plan, PlanFile};
use crate::speech_plan::SpeechPlan;

/// The Windows x64 shared-library archive (`MD-Release`, with TTS) and the Linux x64 one (with TTS). Both unpack their
/// one top folder away, so the runtime sits at `speech/sherpa-onnx/bin` and `.../lib` on either system (DEC-0041).
pub fn sherpa_runtime_plan() -> SpeechPlan {
    let (name, expected_bytes, sha256, licence) = if cfg!(windows) {
        (
            "sherpa-onnx-v2.0.3-win-x64-shared-MD-Release.tar.bz2",
            27_162_680,
            "dd1eea0b1f88733aefebd8397412b7f17d00fa1d44140f4c69d11f060c0156d5",
            "sherpa-onnx: Apache-2.0 (k2-fsa). The Apache notice is in ATTRIBUTIONS.md. The archive's extracted \
             size is 80,342,310 bytes (measured 2026-12-06).",
        )
    } else {
        (
            "sherpa-onnx-v2.0.3-linux-x64-shared.tar.bz2",
            29_936_514,
            "615b1bf0140bf09051c15fde6579e48543696352ebd477217d2e69b49d9aec13",
            "sherpa-onnx: Apache-2.0 (k2-fsa). The Apache notice is in ATTRIBUTIONS.md. The archive is the Linux x64 \
             shared-library build of the same release (size and digest from the release record).",
        )
    };
    SpeechPlan {
        folder: "speech/sherpa-onnx",
        licence,
        archive: true,
        plan: Plan {
            title: format!("sherpa-onnx v2.0.3 runtime ({})", host_name()),
            source_host: "github.com".to_string(),
            files: vec![PlanFile {
                name: name.to_string(),
                url: format!(
                    "https://github.com/k2-fsa/sherpa-onnx/releases/download/v2.0.3/{name}"
                ),
                expected_bytes,
                sha256: sha256.to_string(),
            }],
        },
    }
}

/// The platform named in the plan's title.
fn host_name() -> &'static str {
    if cfg!(windows) {
        "Windows x64, shared MD Release"
    } else {
        "Linux x64, shared"
    }
}
