//! Round trips of `app.toml` settings, the recent vault list and awkward paths.

use proptest::prelude::*;
use studyfrog_config::app::{parse_app_settings, render_app_settings};
use studyfrog_core::settings::{AppSettings, with_opened_vault};

#[test]
fn app_settings_round_trip_awkward_paths_and_track_recent_vaults() {
    let s = AppSettings {
        vault: Some("/home/me/\"notes\" \\ tab\there \u{e9}".into()),
        recent: vec!["/a".into(), "C:\\vault".into()],
        reading_wpm: Some(215),
        answer_engine: studyfrog_core::settings::AnswerEngine::Words,
        choice_grading: studyfrog_core::choice_grading::ChoiceGrading::Zapechelnyuk,
        reading: studyfrog_core::settings::ReadingTuning {
            fast_percent: Some(60),
            slow_percent: Some(250),
            min_words: Some(12),
        },
        settings_tab: Some("rehearsal".into()),
        views_untracked: true,
        library_columns: Some("title,status,due".into()),
        calendar_reviews_off: true,
        slow_answer_notice_off: true,
        stack_tabs: vec!["french:list".into(), "a/b:summary".into()],
        tutorial_offered: true,
        appearance: Default::default(),
        companion_off: true,
        companion_skin: Some("scholar-cap".into()),
        touch_seen: true,
        speech_notice_acknowledged: true,
        ..Default::default()
    };
    assert_eq!(parse_app_settings(&render_app_settings(&s)), Ok(s));
    assert_eq!(parse_app_settings("").unwrap(), AppSettings::default());
    assert!(
        parse_app_settings("colour = \"dark\"\n").is_err(),
        "unknown keys are rejected"
    );

    let first = with_opened_vault(&AppSettings::default(), "/a");
    let second = with_opened_vault(&first, "/b");
    let again = with_opened_vault(&second, "/a");
    assert_eq!(
        (again.vault.as_deref(), again.recent.as_slice()),
        (Some("/a"), ["/a".to_owned(), "/b".to_owned()].as_slice())
    );
    let many = (0..20).fold(AppSettings::default(), |s, i| {
        with_opened_vault(&s, &format!("/v{i}"))
    });
    assert_eq!(many.recent.len(), 8);
    assert_eq!(many.recent[0], "/v19");
}

proptest! {
    #[test]
    fn any_vault_path_round_trips(path in "\\PC{0,40}") {
        let s = AppSettings { first_run: false, memory_best: Vec::new(), vault: Some(path.clone()), recent: vec![path], reading_wpm: None, answer_engine: Default::default(), choice_grading: Default::default(), reading: Default::default(), settings_tab: None, views_untracked: false, library_columns: None, calendar_reviews_off: false, slow_answer_notice_off: false, stack_tabs: Vec::new(), language: None, tutorial_offered: false, appearance: Default::default(), companion_off: false, companion_skin: None, touch_seen: false, speech_model: None, speech_notice_acknowledged: false };
        prop_assert_eq!(parse_app_settings(&render_app_settings(&s)), Ok(s));
    }
}
