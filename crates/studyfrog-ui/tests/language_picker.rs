#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0371: the interface language is chosen on the Appearance tab and shows on the next frame, with no restart.
mod common;

use common::views::{harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_ui::model::ui_language::LanguageMsg;
use studyfrog_ui::model::{apply, ui_language::use_sources};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

/// A second catalogue for the test: German translates two keys, the rest fall back to English.
const SOURCES: &[(&str, &str)] = &[
    (
        "en",
        "settings-language-title = Language\n\
         settings-language-auto = Follow the system language\n\
         ui-settings-app-language-a11y = Language: { $name }\n\
         ui-settings-app-language-hint = Shows the interface in { $name }.\n",
    ),
    (
        "de",
        "settings-language-title = Sprache\n\
         settings-language-auto = Systemsprache folgen\n\
         ui-settings-app-language-a11y = Language: { $name }\n\
         ui-settings-app-language-hint = Shows the interface in { $name }.\n",
    ),
];

fn settings_model() -> studyfrog_ui::model::Model {
    let mut m = open_model();
    m.state.toasts.clear();
    m.state.screen = Screen::Settings;
    m.state.app.settings_tab = Some("appearance".into());
    m
}

#[test]
fn choosing_a_language_changes_the_labels_on_the_next_frame() {
    let mut m = settings_model();
    use_sources(&mut m.state.lang, SOURCES);
    let mut h = harness(m);
    h.run_steps(2);
    h.get_by_label("Language");
    apply(
        &mut h.state_mut().0,
        Msg::Language(LanguageMsg::Choose(Some("de".into()))),
    );
    h.run_steps(1);
    h.get_by_label("Sprache");
    assert!(
        h.query_by_label("Language").is_none(),
        "the old heading is gone"
    );
    assert_eq!(h.state().0.state.app.language.as_deref(), Some("de"));
}

#[test]
fn the_picker_lists_the_catalogue_languages_and_follows_the_system_by_default() {
    let mut h = harness(settings_model());
    h.run_steps(2);
    h.get_by_label("Language: Follow the system language");
    h.get_by_label("Language: English");
    // The picker lists every catalogue language by its own name (STORY-0332), not only English.
    h.get_by_label("Language: Deutsch");
    h.get_by_label("Language: 简体中文");
    h.get_by_label("Language: 繁體中文");
    h.get_by_label("Language: 日本語");
    h.get_by_label("Language: 한국어");
}

#[test]
fn clicking_cjk_languages_in_the_picker_switches_to_japanese_and_simplified_chinese() {
    let mut h = harness(settings_model());
    h.run_steps(2);
    h.get_by_label("Language: 日本語").click();
    h.run_steps(2);
    h.get_by_label("言語");
    assert_eq!(h.state().0.state.app.language.as_deref(), Some("ja"));

    h.get_by_label("言語：简体中文").click();
    h.run_steps(2);
    h.get_by_label("语言");
    assert_eq!(h.state().0.state.app.language.as_deref(), Some("zh-Hans"));
}

#[test]
fn clicking_a_language_in_the_picker_switches_the_labels() {
    let mut m = settings_model();
    use_sources(&mut m.state.lang, SOURCES);
    let mut h = harness(m);
    h.run_steps(2);
    h.get_by_label("Language: Deutsch").click();
    h.run_steps(2);
    h.get_by_label("Sprache");
    assert_eq!(h.state().0.state.app.language.as_deref(), Some("de"));
}

#[test]
fn the_system_locale_selects_a_regional_german_catalogue_when_set_to_auto() {
    let mut m = settings_model();
    use_sources(&mut m.state.lang, SOURCES);
    m.state.lang.os_locale = Some("de-AT".into());
    let mut h = harness(m);
    h.run_steps(2);
    h.get_by_label("Sprache");
    h.get_by_label("Language: Deutsch");
}

#[test]
fn the_language_cells_share_the_card_width_and_reach_across_it() {
    let mut m = settings_model();
    use_sources(&mut m.state.lang, SOURCES);
    let mut h = harness(m);
    h.run_steps(3);
    let cells: Vec<_> = h
        .query_all_by_label_contains("Language: ")
        .map(|n| n.rect())
        .collect();
    assert!(
        cells.len() >= 3,
        "the picker has its cells: {}",
        cells.len()
    );
    let widths: Vec<f32> = cells.iter().map(|r| r.width()).collect();
    let first = widths[0];
    assert!(
        widths.iter().all(|w| (w - first).abs() < 1.0),
        "equal cell widths: {widths:?}"
    );
    let right = cells.iter().map(|r| r.max.x).fold(f32::MIN, f32::max);
    let left = cells.iter().map(|r| r.min.x).fold(f32::MAX, f32::min);
    // Past the reading measure (about 450 points at this width): the cells are not capped at it.
    assert!(
        right > 600.0,
        "the cells reach across the card: {left}..{right}"
    );
}
