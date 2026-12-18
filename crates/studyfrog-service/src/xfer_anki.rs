//! The Anki importer: an `.apkg` file (a zip with the collection as an SQLite file and the media) becomes a bundle.
//! Decks become stacks, basic and cloze notes become cards, tags and pictures are kept, and the review log becomes reviews.

use std::collections::HashMap;
use std::fs;

use rusqlite::{Connection, OpenFlags};
use serde_json::Value;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::review::rating_from_value;

use crate::xfer_anki_db::rows;
use crate::xfer_anki_text::numbers;
pub use crate::xfer_anki_text::{cloze, html_to_text};
use crate::xfer_model::{Bundle, XReview, XStack, item, safe_folder};
use crate::xfer_plan::MAX_ITEMS;
use crate::xfer_zip::read_zip;

/// The folder inside a vault where media files from an Anki import are stored.
const MEDIA_DIR: &str = "images/anki";

/// Parses a JSON object into a map, or an empty map when the text is not an object.
fn json_map(raw: &str) -> HashMap<String, Value> {
    serde_json::from_str::<serde_json::Map<String, Value>>(raw)
        .map(|m| m.into_iter().collect())
        .unwrap_or_default()
}

/// The vault folder for an Anki deck name, with the `::` deck separators turned into folders.
fn deck_folder(name: &str) -> String {
    let parts: Vec<String> = name
        .split("::")
        .map(|p| {
            p.trim()
                .replace(['/', '\\'], "-")
                .trim_start_matches('.')
                .to_owned()
        })
        .filter(|p| !p.is_empty())
        .collect();
    let folder = parts.join("/");
    if safe_folder(&folder) {
        folder
    } else {
        "Anki".to_owned()
    }
}

/// Stores the media files of an Anki collection in the bundle and maps their names to the new ones.
fn media_map(files: &[(String, Vec<u8>)], b: &mut Bundle) -> HashMap<String, String> {
    let names = files
        .iter()
        .find(|(p, _)| p == "media")
        .and_then(|(_, d)| serde_json::from_slice::<serde_json::Map<String, Value>>(d).ok())
        .unwrap_or_default();
    let mut map = HashMap::new();
    for (num, name) in names {
        let (Some(name), Some((_, data))) = (name.as_str(), files.iter().find(|(p, _)| *p == num))
        else {
            continue;
        };
        let clean = name.replace(['/', '\\'], "-");
        if clean.starts_with('.') || !clean.contains('.') {
            continue;
        }
        let path = format!("{MEDIA_DIR}/{clean}");
        b.files.push((path.clone(), data.clone()));
        map.insert(name.to_lowercase(), path);
    }
    map
}

mod collection;
pub use collection::*;
