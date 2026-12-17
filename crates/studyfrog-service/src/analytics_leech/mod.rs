//! Leeches and confusion pairs of the vault (STORY-0104): the review history, the time spent in runs, the
//! stability now, and for items that lapse often their words, tags and links.

use crate::analytics::History;
use crate::session::VaultSession;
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

mod leeches_of;
mod max_leeches;

pub use leeches_of::*;
pub use max_leeches::*;
