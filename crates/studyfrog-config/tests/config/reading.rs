//! The reading speed and the answer engine and thresholds of `app.toml`: read, defaulted and checked.

use studyfrog_config::app::{parse_app_settings, render_app_settings};

#[test]
fn reading_speed_is_stored_and_must_be_plausible() {
    assert_eq!(
        parse_app_settings("reading_wpm = 215\n")
            .unwrap()
            .reading_wpm,
        Some(215)
    );
    assert_eq!(parse_app_settings("").unwrap().reading_wpm, None);
    for bad in ["reading_wpm = 10\n", "reading_wpm = 5000\n"] {
        let e = parse_app_settings(&format!("vault = \"/v\"\n{bad}")).unwrap_err();
        assert!(
            e.message.contains("between 50 and 1000") && e.line == Some(2),
            "{e:?}"
        );
    }
    assert!(parse_app_settings("reading_wpm = \"fast\"\n").is_err());
}

#[test]
fn answer_engine_and_reading_thresholds_are_read_and_checked() {
    use studyfrog_core::settings::AnswerEngine;
    let ok = parse_app_settings("answer_engine = \"words\"\nreading_fast_percent = 60\nreading_slow_percent = 250\nreading_min_words = 12\n").unwrap();
    assert_eq!(ok.answer_engine, AnswerEngine::Words);
    assert_eq!(
        (
            ok.reading.fast_percent,
            ok.reading.slow_percent,
            ok.reading.min_words
        ),
        (Some(60), Some(250), Some(12))
    );
    assert_eq!(
        parse_app_settings("").unwrap().answer_engine,
        AnswerEngine::Auto
    );
    for (bad, needle) in [
        ("answer_engine = \"magic\"\n", "\"auto\" or \"words\""),
        (
            "reading_fast_percent = 5\n",
            "reading_fast_percent must be between 10 and 100",
        ),
        ("reading_fast_percent = 101\n", "between 10 and 100"),
        (
            "reading_slow_percent = 50\n",
            "reading_slow_percent must be between 100 and 1000",
        ),
        (
            "reading_min_words = 0\n",
            "reading_min_words must be between 1 and 200",
        ),
    ] {
        let e = parse_app_settings(&format!("vault = \"/v\"\n{bad}")).unwrap_err();
        assert!(
            e.message.contains(needle) && e.line == Some(2),
            "{needle}: {e:?}"
        );
    }
    assert!(
        !render_app_settings(&Default::default()).contains("answer_engine"),
        "defaults are not written"
    );
}
