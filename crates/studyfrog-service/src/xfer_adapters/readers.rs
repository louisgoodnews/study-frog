//! The byte readers: each turns the bytes of one format into a bundle, or says why it cannot.

use crate::xfer_model::Bundle;
use crate::xfer_zip::read_zip;

/// The bytes as UTF-8 text, or an error saying the file is not text.
fn text(bytes: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(bytes).map_err(|_| "the file is not valid UTF-8 text".to_owned())
}

/// Reads a StudyFrog JSON export.
pub(super) fn json(bytes: &[u8]) -> Result<Bundle, String> {
    crate::xfer_json::from_json(text(bytes)?)
}

/// Reads a StudyFrog TOML export.
pub(super) fn toml(bytes: &[u8]) -> Result<Bundle, String> {
    crate::xfer_toml::from_toml(text(bytes)?)
}

/// Reads a StudyFrog RON export.
pub(super) fn ron(bytes: &[u8]) -> Result<Bundle, String> {
    crate::xfer_ron::from_ron(text(bytes)?)
}

/// Reads CSV or TSV cards with the default column choices.
pub(super) fn csv(bytes: &[u8]) -> Result<Bundle, String> {
    crate::xfer_csv::read_cards(bytes, &Default::default()).map(|r| r.bundle)
}

/// Reads an Anki package (.apkg) into a bundle.
pub(super) fn anki(bytes: &[u8]) -> Result<Bundle, String> {
    crate::xfer_anki::from_apkg(bytes)
}

/// A zip is a StudyFrog export (export.json, export.toml, export.ron) or an Obsidian vault.
pub(super) fn zip(bytes: &[u8]) -> Result<Bundle, String> {
    let files = read_zip(bytes)?;
    let parsed = if let Some((_, doc)) = files.iter().find(|(p, _)| p == "export.json") {
        Some(json(doc))
    } else if let Some((_, doc)) = files.iter().find(|(p, _)| p == "export.toml") {
        Some(toml(doc))
    } else if let Some((_, doc)) = files.iter().find(|(p, _)| p == "export.ron") {
        Some(ron(doc))
    } else {
        None
    };
    let Some(res) = parsed else {
        return crate::xfer_obsidian::from_entries(&files);
    };
    let mut b = res?;
    b.files = files
        .into_iter()
        .filter_map(|(p, d)| p.strip_prefix("files/").map(|r| (r.to_owned(), d)))
        .collect();
    Ok(b)
}
