//! The speech download plans offered by the setup wizard (STORY-0321): what is listed, where it comes from, its digests,
//! and that the Kokoro plan leaves out espeak-ng-data (DEC-0031) and no unverified model is offered (DEC-0033).

use studyfrog_net::speech_plan::{kokoro_model_plan, speech_offers};

fn is_hex_digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

#[test]
fn the_wizard_offers_the_three_verified_speech_models_and_the_runtime_on_windows_and_linux() {
    let folders: Vec<&str> = speech_offers().iter().map(|o| o.folder).collect();
    let mut expected = vec![
        "speech/parakeet-tdt-0.6b-v3-int8",
        "speech/whisper-small-int8",
        "speech/kokoro-en",
    ];
    if cfg!(any(windows, target_os = "linux")) {
        expected.push("speech/sherpa-onnx");
    }
    assert_eq!(folders, expected);
    for offer in speech_offers() {
        assert!(!offer.licence.trim().is_empty(), "{}", offer.folder);
        assert!(!offer.plan.title.to_lowercase().contains("piper"));
    }
}

#[test]
fn every_offered_file_has_a_pinned_digest_size_and_a_hugging_face_or_release_url() {
    for offer in speech_offers() {
        let host = if offer.archive {
            "github.com"
        } else {
            "huggingface.co"
        };
        assert_eq!(offer.plan.source_host, host, "{}", offer.folder);
        assert!(!offer.plan.files.is_empty(), "{}", offer.folder);
        for file in &offer.plan.files {
            assert!(is_hex_digest(&file.sha256), "{}", file.name);
            assert!(file.expected_bytes > 0, "{}", file.name);
            assert!(
                file.url.starts_with(&format!("https://{host}/")),
                "{}",
                file.url
            );
            if !offer.archive {
                assert!(
                    file.url.ends_with(&format!("/resolve/main/{}", file.name)),
                    "{}",
                    file.url
                );
            }
        }
    }
}

#[test]
fn the_kokoro_plan_is_the_model_and_voices_without_espeak_ng_data() {
    let plan = kokoro_model_plan().plan;
    let names: Vec<&str> = plan.files.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "model.onnx",
            "voices.bin",
            "tokens.txt",
            "lexicon-us-en.txt"
        ]
    );
    for file in &plan.files {
        assert!(!file.name.contains("espeak"), "{}", file.name);
        assert!(!file.url.contains("espeak"), "{}", file.url);
    }
}

#[test]
fn the_kokoro_licence_notice_names_the_espeak_data_question() {
    let licence = kokoro_model_plan().licence;
    assert!(licence.contains("espeak-ng-data"), "{licence}");
    assert!(licence.contains("not stated"), "{licence}");
}

#[test]
fn the_parakeet_and_whisper_plans_hold_the_int8_files_only() {
    let parakeet: Vec<String> = speech_offers()[0]
        .plan
        .files
        .iter()
        .map(|f| f.name.clone())
        .collect();
    assert_eq!(
        parakeet,
        [
            "encoder.int8.onnx",
            "decoder.int8.onnx",
            "joiner.int8.onnx",
            "tokens.txt"
        ]
    );
    let whisper: Vec<String> = speech_offers()[1]
        .plan
        .files
        .iter()
        .map(|f| f.name.clone())
        .collect();
    assert_eq!(
        whisper,
        [
            "small-encoder.int8.onnx",
            "small-decoder.int8.onnx",
            "small-tokens.txt"
        ]
    );
}
