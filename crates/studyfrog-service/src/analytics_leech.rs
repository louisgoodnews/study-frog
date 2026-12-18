//! Leeches and confusion pairs of the vault (STORY-0104): the review history, the time spent in runs, the
//! stability now, and for items that lapse often their words, tags and links.

use std::collections::HashMap;

use studyfrog_core::review::Rating;
use studyfrog_core::uid::Uid;
use studyfrog_report::confusion::{
    ConfusionPair, PairInput, confusion_pairs, pair_rules_default, tag_set, token_set,
};
use studyfrog_report::leech::{LeechInput, LeechItem, find_leeches, leech_rules_default};
use studyfrog_report::session_log::SessionSample;
use studyfrog_store::analytics_rows::{ItemFact, load_all_links, load_all_tags, load_item_facts};
use studyfrog_store::error::StoreError;
use studyfrog_store::schedule::load_all_mem_states;

use crate::analytics::History;
use crate::session::VaultSession;

/// Leeches shown at most.
pub const MAX_LEECHES: usize = 50;
/// Confusion pairs shown at most.
pub const MAX_PAIRS: usize = 30;

/// A leech with what the screen shows of it.
#[derive(Debug, Clone, PartialEq)]
pub struct LeechRow {
    /// The item.
    pub uid: Uid,
    /// Its title.
    pub title: String,
    /// The folder of its stack (`""` for a loose item).
    pub folder: String,
    /// The diagnosis.
    pub leech: LeechItem,
}

/// A confusion pair with what the screen shows of it.
#[derive(Debug, Clone, PartialEq)]
pub struct PairRow {
    /// The first item and its title.
    pub a: (Uid, String),
    /// The second item and its title.
    pub b: (Uid, String),
    /// The folders of their stacks.
    pub folders: (String, String),
    /// The diagnosis.
    pub pair: ConfusionPair,
}

/// The day number of a timestamp in milliseconds at a UTC offset in minutes.
fn day_of(ms: i64, offset: i32) -> i64 {
    (ms + i64::from(offset) * 60_000).div_euclid(86_400_000)
}

/// Ratings and lapse days of each item, in order.
fn histories(h: &History) -> HashMap<Uid, (Vec<Rating>, Vec<i64>)> {
    let mut by: HashMap<Uid, (Vec<Rating>, Vec<i64>)> = HashMap::new();
    for r in h.rows {
        let e = by.entry(r.item).or_default();
        if r.rating == Rating::Again && !e.0.is_empty() {
            let day = day_of(r.at_ms, (h.offset_of)(r.at_ms));
            if e.1.last() != Some(&day) {
                e.1.push(day);
            }
        }
        e.0.push(r.rating);
    }
    by
}

/// The words of an item's file without its front matter, or none when it cannot be read.
fn words(session: &VaultSession, f: &ItemFact) -> Vec<u32> {
    let text = std::fs::read_to_string(session.root.join(&f.path)).unwrap_or_default();
    let body = text
        .strip_prefix("---")
        .and_then(|t| t.split_once("\n---").map(|x| x.1))
        .unwrap_or(&text);
    token_set(&format!("{} {body}", f.title))
}

/// The lower-case file stem of a vault path, without its folder or the .md extension.
fn stem(path: &str) -> String {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.trim_end_matches(".md").to_lowercase()
}

mod lookup;
pub use lookup::*;
