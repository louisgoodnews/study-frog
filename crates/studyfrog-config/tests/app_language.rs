//! TASK-0371: the `language` key of `app.toml`. `auto` and a language tag are accepted, an unknown value is an error
//! that names the key, and `auto` is not written (it is the default).
use studyfrog_config::app::{parse_app_settings, render_app_settings};
use studyfrog_core::settings::AppSettings;

#[test]
fn auto_and_a_language_tag_are_accepted() {
    assert_eq!(
        parse_app_settings("language = \"auto\"\n")
            .expect("valid")
            .language,
        None
    );
    assert_eq!(
        parse_app_settings("language = \"en\"\n")
            .expect("valid")
            .language
            .as_deref(),
        Some("en")
    );
    assert_eq!(
        parse_app_settings("language = \"de-AT\"\n")
            .expect("valid")
            .language
            .as_deref(),
        Some("de-AT")
    );
}

#[test]
fn an_unknown_value_is_an_error_that_names_the_key() {
    for bad in [
        "language = \"not a language\"\n",
        "language = \"klingon\"\n",
        "language = \"\"\n",
    ] {
        let err = parse_app_settings(bad).expect_err("rejected");
        assert!(err.message.contains("language"), "{err}");
        assert_eq!(err.line, Some(1), "{err}");
    }
}

#[test]
fn auto_is_not_written_and_a_tag_reads_back() {
    assert!(!render_app_settings(&AppSettings::default()).contains("language"));
    let chosen = AppSettings {
        language: Some("de".to_owned()),
        ..AppSettings::default()
    };
    let text = render_app_settings(&chosen);
    assert!(text.contains("language = \"de\""));
    assert_eq!(parse_app_settings(&text), Ok(chosen));
}
