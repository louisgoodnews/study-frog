//! Resolver checks. Each English message formatted with its declared arguments gives no resolver
//! error, and every translation uses the same `$arguments` as English. A `{ $name }` missing from a
//! language would otherwise show as `{$name}` in the interface.

#[allow(dead_code)] // each test file uses part of the shared helpers
mod ftl_common;

use std::collections::HashMap;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use studyfrog_i18n::bundle::build_bundle;
use studyfrog_i18n::embedded::{SOURCES, load_embedded};
use studyfrog_i18n::lookup::try_t;
use studyfrog_i18n::registry::KEYS;
use unic_langid::LanguageIdentifier;

#[test]
fn embedded_catalogues_resolve_all_keys_cleanly() {
    for (tag, _) in SOURCES {
        let catalogue =
            load_embedded(tag).unwrap_or_else(|e| panic!("load_embedded({tag}) failed: {e}"));
        for key in ["games-math-verdict-row", "games-mock-by-topic"]
            .into_iter()
            .chain(KEYS.iter().map(|entry| entry.key))
        {
            let text =
                try_t(&catalogue, key).unwrap_or_else(|e| panic!("{tag} missing {key}: {e}"));
            assert!(
                !text.contains("# Draft translation"),
                "{tag} {key} leaked comment: {text}"
            );
        }
    }
}

#[test]
fn english_messages_format_without_resolver_errors() {
    let english = english_files();
    assert!(!english.is_empty(), "no English .ftl file found");
    let failures: Vec<String> = english
        .iter()
        .flat_map(|(_, text)| resolver_failures(text))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_translation_uses_the_english_arguments() {
    let english: HashMap<String, String> = english_files()
        .into_iter()
        .flat_map(|(_, text)| full_messages(&text))
        .collect();
    let failures: Vec<String> = ftl_common::locale_files()
        .iter()
        .filter(|(language, _)| language != "en")
        .flat_map(|(language, path)| argument_failures(language, path, &english))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The text of every English `.ftl` file, as `(path, text)`.
fn english_files() -> Vec<(String, String)> {
    ftl_common::locale_files()
        .into_iter()
        .filter(|(language, _)| language == "en")
        .map(|(_, path)| {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("readable .ftl file: {e}"));
            (path.display().to_string(), text)
        })
        .collect()
}

/// Format every message of one English source with its declared arguments; describe each resolver error.
fn resolver_failures(text: &str) -> Vec<String> {
    let bundle = bundle_for("en", text);
    full_messages(text)
        .into_iter()
        .filter_map(|(id, value)| resolver_error(&bundle, &id, &value))
        .collect()
}

/// The resolver errors of one message, formatted with a value for each of its variables.
fn resolver_error(bundle: &FluentBundle<FluentResource>, id: &str, value: &str) -> Option<String> {
    let mut args = FluentArgs::new();
    for name in ftl_common::variables(value) {
        if value.contains(&format!("${name} ->")) || value.contains(&format!("${name}->")) {
            args.set(name, 1_i64);
        } else {
            args.set(name, "x");
        }
    }
    let message = bundle.get_message(id)?;
    let pattern = message.value()?;
    let mut errors = Vec::new();
    bundle.format_pattern(pattern, Some(&args), &mut errors);
    (!errors.is_empty()).then(|| format!("{id}: {errors:?}"))
}

/// The translation's messages whose `$arguments` differ from the English message of the same id.
fn argument_failures(
    language: &str,
    path: &std::path::Path,
    english: &HashMap<String, String>,
) -> Vec<String> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("readable .ftl file: {e}"));
    full_messages(&text)
        .into_iter()
        .filter_map(|(id, value)| {
            let source = english.get(&id)?;
            let (used, wanted) = (ftl_common::variables(&value), ftl_common::variables(source));
            (used != wanted)
                .then(|| format!("{language} {id}: uses {used:?}, English uses {wanted:?}"))
        })
        .collect()
}

/// A bundle for one `.ftl` text, built the same way the catalogue builds it.
fn bundle_for(tag: &str, text: &str) -> FluentBundle<FluentResource> {
    let language: LanguageIdentifier = tag
        .parse()
        .unwrap_or_else(|e| panic!("valid tag {tag}: {e}"));
    build_bundle(language, text).unwrap_or_else(|e| panic!("English source bundles: {e}"))
}

/// Extract `(id, full_value)` pairs including indented continuation lines for multi-line selectors.
fn full_messages(source: &str) -> Vec<(String, String)> {
    let (mut out, mut active): (Vec<(String, String)>, bool) = (Vec::new(), false);
    for line in source.lines() {
        if line.starts_with(|c: char| c.is_ascii_alphabetic()) {
            if let Some((id, val)) = line.split_once('=') {
                out.push((id.trim_end().to_owned(), val.trim().to_owned()));
                active = true;
            }
        } else if active && (line.starts_with(' ') || line.starts_with('\t')) {
            if let Some((_, val)) = out.last_mut() {
                val.push('\n');
                val.push_str(line);
            }
        } else if !line.trim().is_empty() {
            active = false;
        }
    }
    out
}
