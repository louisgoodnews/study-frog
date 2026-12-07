//! STT argument building and transcript parsing. Pure: no process and no file is needed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;

use studyfrog_speech::choice::SpeechModel;
use studyfrog_speech::stt_args::{Language, build_args, language_of, whisper_code};
use studyfrog_speech::stt_parse::parse_text;

fn args_for(model: SpeechModel, language: Language) -> Vec<String> {
    build_args(model, Path::new("/m/x"), language, Path::new("/a.wav"))
}

#[test]
fn parakeet_args_name_the_transducer_and_no_language() {
    let args = args_for(SpeechModel::Parakeet, Language::German);
    assert!(args.contains(&"--model-type=nemo_transducer".to_string()));
    assert!(
        args.iter()
            .any(|a| a.starts_with("--encoder=") && a.ends_with("encoder.int8.onnx"))
    );
    assert!(!args.iter().any(|a| a.starts_with("--whisper")));
    assert_eq!(args.last().map(String::as_str), Some("/a.wav"));
}

#[test]
fn whisper_args_pass_the_language_code() {
    let german = args_for(SpeechModel::Whisper, Language::German);
    assert!(german.contains(&"--whisper-language=de".to_string()));
    let english = args_for(SpeechModel::Whisper, Language::English);
    assert!(english.contains(&"--whisper-language=en".to_string()));
    assert_eq!(whisper_code(Language::English), "en");
}

#[test]
fn whisper_args_use_the_int8_files_and_the_thread_count() {
    let args = args_for(SpeechModel::Whisper, Language::English);
    assert!(
        args.iter()
            .any(|a| a.starts_with("--whisper-encoder=") && a.ends_with("small-encoder.int8.onnx"))
    );
    assert!(
        args.iter()
            .any(|a| a.starts_with("--whisper-decoder=") && a.ends_with("small-decoder.int8.onnx"))
    );
    assert!(args.contains(&"--num-threads=4".to_string()));
}

#[test]
fn parse_takes_the_text_field_of_the_last_json_line() {
    let out = "recognizer created in 1.2 s\n{\"lang\": \"\", \"text\": \" hallo welt \", \"tokens\": []}\nElapsed\n";
    assert_eq!(parse_text(out).as_deref(), Some("hallo welt"));
}

#[test]
fn parse_is_none_without_a_text_line() {
    assert_eq!(parse_text("Elapsed seconds: 0.1 s\n"), None);
    assert_eq!(parse_text("{\"lang\": \"\"}\n"), None);
}

#[test]
fn a_german_card_dictates_in_german_and_others_in_english() {
    for tag in ["de", "German", "de-DE", "de_AT", " DE "] {
        assert_eq!(language_of(Some(tag)), Language::German, "{tag}");
    }
    for tag in ["en", "English", "en-GB", "fr"] {
        assert_eq!(language_of(Some(tag)), Language::English, "{tag}");
    }
    assert_eq!(language_of(None), Language::English);
}

#[test]
fn a_german_card_reaches_whisper_as_de() {
    let args = build_args(
        SpeechModel::Whisper,
        Path::new("/m/x"),
        language_of(Some("de")),
        Path::new("/a.wav"),
    );
    assert!(args.contains(&"--whisper-language=de".to_string()));
}
