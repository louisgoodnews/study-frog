//! The key registry and the English catalogue agree: every registry entry's English text is the
//! source of its message, every English message has an entry, and plain keys resolve to their text.

use studyfrog_i18n::embedded::SOURCES;
use studyfrog_i18n::registry::KEYS;
use studyfrog_i18n::{load_embedded, try_t};

/// The English source text, from `SOURCES`.
fn english_source() -> &'static str {
    SOURCES
        .iter()
        .find(|(tag, _)| *tag == "en")
        .map_or("", |(_, text)| *text)
}

/// The `(key, raw value)` pairs of a `.ftl` source, one per `key = value` line.
fn messages(source: &str) -> Vec<(&str, &str)> {
    source
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once(" = "))
        .map(|(key, value)| (key.trim(), value.trim()))
        .collect()
}

#[test]
fn every_registry_entry_is_the_english_source_text() {
    let source = messages(english_source());
    for entry in KEYS {
        let raw = source
            .iter()
            .find(|(key, _)| *key == entry.key)
            .map(|(_, value)| *value);
        assert_eq!(raw, Some(entry.english), "key {}", entry.key);
    }
}

#[test]
fn plain_registry_keys_resolve_to_their_english_text() {
    let catalogue = load_embedded("en").expect("embedded English loads");
    for entry in KEYS.iter().filter(|entry| !entry.english.contains("{ $")) {
        let text = try_t(&catalogue, entry.key).expect("key exists");
        assert_eq!(text, entry.english, "key {}", entry.key);
    }
}

#[test]
fn every_english_message_is_in_the_registry() {
    for (key, _) in messages(english_source()) {
        assert!(
            KEYS.iter().any(|entry| entry.key == key),
            "{key} is not in the registry"
        );
    }
}
