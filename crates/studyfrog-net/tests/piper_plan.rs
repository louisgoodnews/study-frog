//! The German Piper voice plan (STORY-0270): its pinned digests, sizes and URLs, its credit notice, and that it is
//! offered only after the notice is shown (DEC-0033). Nothing here touches the network.

use studyfrog_net::model_plan::total_bytes;
use studyfrog_net::piper_plan::{german_piper_offers, piper_de_thorsten_plan};
use studyfrog_net::speech_plan::speech_offers;

fn is_hex_digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

#[test]
fn the_model_and_config_have_the_pinned_size_digest_and_url() {
    let plan = piper_de_thorsten_plan();
    assert_eq!(plan.folder, "speech/piper-de-thorsten-medium");
    assert!(!plan.archive);
    assert_eq!(plan.plan.source_host, "huggingface.co");
    let files: Vec<(&str, u64, &str, &str)> = plan
        .plan
        .files
        .iter()
        .map(|f| {
            (
                f.name.as_str(),
                f.expected_bytes,
                f.sha256.as_str(),
                f.url.as_str(),
            )
        })
        .collect();
    assert_eq!(
        files,
        vec![
            (
                "de_DE-thorsten-medium.onnx",
                63_221_984,
                "fd270eb3d1ebf91d763f8a0f949b1b1bebdfefaea18c3aaf8577dd34536e064f",
                "https://huggingface.co/rhasspy/piper-voices/resolve/main/de/de_DE/thorsten/medium/de_DE-thorsten-medium.onnx",
            ),
            (
                "de_DE-thorsten-medium.onnx.json",
                6_455,
                "e5bb7410dcbbcc0be6f4544f6bc66612b315ab5cb3099ec44bb46d860bc7cca9",
                "https://huggingface.co/rhasspy/piper-voices/resolve/main/de/de_DE/thorsten/medium/de_DE-thorsten-medium.onnx.json",
            ),
        ]
    );
    assert_eq!(total_bytes(&plan.plan), 63_228_439);
}

#[test]
fn every_file_digest_is_lowercase_hex_and_the_size_is_positive() {
    for file in piper_de_thorsten_plan().plan.files {
        assert!(is_hex_digest(&file.sha256), "{}", file.name);
        assert!(file.expected_bytes > 0, "{}", file.name);
    }
}

#[test]
fn the_credit_notice_names_the_dataset_and_the_software_with_their_licences() {
    let licence = piper_de_thorsten_plan().licence;
    for needle in [
        "Thorsten Müller",
        "CC0-1.0",
        "https://github.com/thorstenMueller/Thorsten-Voice",
        "rhasspy",
        "MIT",
        "https://github.com/rhasspy/piper",
        "unknown",
    ] {
        assert!(licence.contains(needle), "missing {needle}");
    }
}

#[test]
fn the_piper_voice_is_not_offered_until_the_notice_is_shown() {
    assert!(german_piper_offers(false).is_empty());
    let shown = german_piper_offers(true);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0], piper_de_thorsten_plan());
}

#[test]
fn the_piper_voice_is_not_in_the_wizard_speech_offers() {
    for offer in speech_offers() {
        assert_ne!(offer.folder, "speech/piper-de-thorsten-medium");
    }
}
