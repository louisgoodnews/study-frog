//! The parsed preview of an editor's text, kept in egui's memory so it is parsed only when the text changes.

use std::sync::Arc;

use eframe::egui::{self, Id};
use studyfrog_md::blocks::{Block, parse_blocks};

/// A cached parse of a Markdown text, stored with the text it came from.
pub(super) type Cached = Arc<(String, Vec<Block>)>;

/// Returns the parsed blocks of the text, reusing the cached parse while the text is unchanged.
pub(super) fn blocks_of(ui: &egui::Ui, id: Id, text: &str) -> Arc<(String, Vec<Block>)> {
    let key = id.with("blocks");
    if let Some(hit) = ui
        .data(|d| d.get_temp::<Cached>(key))
        .filter(|c| c.0 == text)
    {
        return hit;
    }
    let shown = studyfrog_md::cloze::preview_cloze(text);
    let fresh: Cached = Arc::new((text.to_owned(), parse_blocks(&shown)));
    ui.data_mut(|d| d.insert_temp(key, fresh.clone()));
    fresh
}
