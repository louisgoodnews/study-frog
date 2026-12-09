//! Every `.ftl` file under `locales/` parses with `FluentResource::try_new`. A parse error fails
//! the test, with the parser's messages.

#[allow(dead_code)] // each test file uses part of the shared helpers
mod ftl_common;

use fluent_bundle::FluentResource;

#[test]
fn every_ftl_file_parses() {
    let files = ftl_common::locale_files();
    assert!(!files.is_empty(), "no .ftl files found under locales/");
    let failures: Vec<String> = files
        .iter()
        .filter_map(|(language, path)| parse_failure(language, path))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The parser's errors for one file, described for the failure message, or `None` when it parses.
fn parse_failure(language: &str, path: &std::path::Path) -> Option<String> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("readable .ftl file: {e}"));
    let (_, errors) = FluentResource::try_new(text).err()?;
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    Some(format!(
        "{language} {}: {}",
        path.display(),
        messages.join("; ")
    ))
}
