//! The language asked for: the setting, or the operating system's locale when the setting is `auto`.
use studyfrog_i18n::{normalise_locale, requested_tag};

#[test]
fn auto_follows_the_operating_system_locale() {
    assert_eq!(requested_tag("auto", Some("de-DE")), "de-DE");
}

#[test]
fn auto_without_a_usable_locale_asks_for_english() {
    assert_eq!(requested_tag("auto", None), "en");
    assert_eq!(requested_tag("auto", Some("C.UTF-8")), "en");
    assert_eq!(requested_tag("auto", Some("POSIX")), "en");
}

#[test]
fn a_named_language_wins_over_the_locale() {
    assert_eq!(requested_tag("fr", Some("de-DE")), "fr");
}

#[test]
fn posix_locales_become_language_tags() {
    assert_eq!(normalise_locale("de_AT.UTF-8").as_deref(), Some("de-AT"));
    assert_eq!(normalise_locale("en_US@euro").as_deref(), Some("en-US"));
    assert_eq!(normalise_locale(""), None);
}
