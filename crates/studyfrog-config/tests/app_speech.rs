//! STORY-0320, DEC-0035: the speech-to-text model the user chose is stored in `app.toml` and reads back; nothing saved
//! means the recommended model is used, so no line is written.
use studyfrog_config::app::{parse_app_settings, render_app_settings};
use studyfrog_core::settings::AppSettings;

#[test]
fn a_file_without_the_key_has_no_chosen_model() {
    let s = parse_app_settings("reading_wpm = 200\n").expect("valid");
    assert_eq!(s.speech_model, None);
}

#[test]
fn the_chosen_model_is_written_only_when_set_and_reads_back() {
    assert!(!render_app_settings(&AppSettings::default()).contains("speech_model"));

    let chosen = AppSettings {
        speech_model: Some("whisper-small-int8".to_owned()),
        ..AppSettings::default()
    };
    let text = render_app_settings(&chosen);
    assert!(text.contains("speech_model = \"whisper-small-int8\""));
    assert_eq!(parse_app_settings(&text), Ok(chosen));
}

#[test]
fn the_voice_notice_is_unacknowledged_by_default_and_written_only_when_acknowledged() {
    let s = parse_app_settings("reading_wpm = 200\n").expect("valid");
    assert!(!s.speech_notice_acknowledged);
    assert!(!render_app_settings(&AppSettings::default()).contains("speech_notice_acknowledged"));

    let done = AppSettings {
        speech_notice_acknowledged: true,
        ..AppSettings::default()
    };
    let text = render_app_settings(&done);
    assert!(text.contains("speech_notice_acknowledged = true"));
    assert_eq!(parse_app_settings(&text), Ok(done));
}
