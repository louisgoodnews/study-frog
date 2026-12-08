//! The German Piper voice download (STORY-0270, DEC-0030, DEC-0033): the `de_DE-thorsten-medium` ONNX model and its
//! config, run through sherpa-onnx. It is not in `speech_offers`. It is offered only when the credit notice is shown
//! (`german_piper_offers`). Pure data, no I/O.

use crate::model_plan::{Plan, PlanFile};
use crate::speech_plan::SpeechPlan;

/// The German Piper voice `de_DE-thorsten-medium` from `rhasspy/piper-voices`: the `.onnx` model and its `.onnx.json`
/// config. Sizes and digests are the Hugging Face LFS record (model) and the downloaded file (config, whose git blob
/// ID is `b1cb33f3c82ff46c225e760037988d4133f3bfda`). The `espeak-ng-data` folder is not in this plan (DEC-0031).
pub fn piper_de_thorsten_plan() -> SpeechPlan {
    const REPO: &str = "rhasspy/piper-voices";
    const DIR: &str = "de/de_DE/thorsten/medium";
    SpeechPlan {
        folder: "speech/piper-de-thorsten-medium",
        licence: "Piper voice de_DE-thorsten-medium: licence unknown per file (DEC-0033). Trained on the Thorsten-Voice \
                  dataset by Thorsten Müller (CC0-1.0, https://github.com/thorstenMueller/Thorsten-Voice). Piper \
                  (rhasspy, MIT, https://github.com/rhasspy/piper) is the software that runs it.",
        archive: false,
        plan: Plan {
            title: "German Piper voice de_DE-thorsten-medium (model and config)".to_string(),
            source_host: "huggingface.co".to_string(),
            files: vec![
                piper_file(
                    REPO,
                    DIR,
                    "de_DE-thorsten-medium.onnx",
                    63_221_984,
                    "fd270eb3d1ebf91d763f8a0f949b1b1bebdfefaea18c3aaf8577dd34536e064f",
                ),
                piper_file(
                    REPO,
                    DIR,
                    "de_DE-thorsten-medium.onnx.json",
                    6_455,
                    "e5bb7410dcbbcc0be6f4544f6bc66612b315ab5cb3099ec44bb46d860bc7cca9",
                ),
            ],
        },
    }
}

/// One file under a folder of a Hugging Face repository, named by its file name in the target folder.
fn piper_file(repo: &str, dir: &str, name: &str, expected_bytes: u64, sha256: &str) -> PlanFile {
    PlanFile {
        name: name.to_string(),
        url: format!("https://huggingface.co/{repo}/resolve/main/{dir}/{name}"),
        expected_bytes,
        sha256: sha256.to_string(),
    }
}

/// The German Piper offers the wizard may list. Empty unless the credit notice is shown (DEC-0033): the caller passes
/// `true` only after the notice that names Thorsten Müller (CC0-1.0) and Piper (MIT) has been displayed.
pub fn german_piper_offers(credit_notice_shown: bool) -> Vec<SpeechPlan> {
    if credit_notice_shown {
        vec![piper_de_thorsten_plan()]
    } else {
        Vec::new()
    }
}
