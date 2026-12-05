//! STORY-0320: the fallback rule and the chooser text (DEC-0035).

use studyfrog_speech::choice::{
    FALLBACK, RECOMMENDED, SpeechModel, model_from_name, model_name, resolve,
};
use studyfrog_speech::choice_text::{CHOOSER_ROWS, in_use_message, row_for};

#[test]
fn chosen_model_is_used_when_it_loads() {
    let r = resolve(SpeechModel::Parakeet, |_| true).expect("a model loads");
    assert_eq!(r.model, SpeechModel::Parakeet);
    assert!(!r.fallback);
}

#[test]
fn whisper_is_the_fallback_when_the_chosen_model_fails() {
    let r = resolve(SpeechModel::Parakeet, |m| m == SpeechModel::Whisper).expect("fallback loads");
    assert_eq!(r.model, SpeechModel::Whisper);
    assert!(r.fallback);
}

#[test]
fn no_model_when_neither_loads() {
    assert_eq!(resolve(SpeechModel::Parakeet, |_| false), None);
}

#[test]
fn whisper_chosen_and_failing_has_no_other_fallback() {
    assert_eq!(resolve(SpeechModel::Whisper, |_| false), None);
    assert_eq!(FALLBACK, SpeechModel::Whisper);
}

#[test]
fn parakeet_is_recommended_and_preselected() {
    assert_eq!(RECOMMENDED, SpeechModel::Parakeet);
    assert!(row_for(RECOMMENDED).title.contains("recommended"));
}

#[test]
fn stored_names_round_trip() {
    for m in [SpeechModel::Parakeet, SpeechModel::Whisper] {
        assert_eq!(model_from_name(model_name(m)), Some(m));
    }
    assert_eq!(model_from_name("unknown"), None);
}

#[test]
fn chooser_text_has_no_parakeet_memory_figure_and_no_latency_budget() {
    let parakeet = row_for(SpeechModel::Parakeet);
    assert!(
        !parakeet.memory.chars().any(|c| c.is_ascii_digit()),
        "no number for Parakeet memory"
    );
    assert!(!parakeet.memory.contains("GB"));
    for row in CHOOSER_ROWS {
        let all = [
            row.answer_time,
            row.download,
            row.accuracy,
            row.memory,
            row.licence,
        ]
        .join(" ");
        assert!(!all.to_lowercase().contains("budget"));
        assert!(
            !all.contains("1.4"),
            "the 1.4 GB Parakeet figure must not appear"
        );
    }
}

#[test]
fn chooser_text_states_the_small_sample_caveat() {
    for row in CHOOSER_ROWS {
        assert!(row.accuracy.contains("too small"));
        assert!(row.accuracy.contains("6 clips"));
    }
}

#[test]
fn in_use_message_names_the_model_and_says_when_it_is_the_fallback() {
    let plain = in_use_message(SpeechModel::Parakeet, false);
    assert!(plain.contains("Parakeet TDT v3"));
    assert!(!plain.contains("fallback"));
    let fell_back = in_use_message(SpeechModel::Whisper, true);
    assert!(fell_back.contains("Whisper small"));
    assert!(fell_back.contains("fallback"));
}
