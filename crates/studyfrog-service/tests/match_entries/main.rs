#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Integration tests for `studyfrog_service::match_entries` (`Uid`, due status, familiarity, sampling).

use std::fs;
use std::path::{Path, PathBuf};
use studyfrog_core::review::Rating;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::match_entries::{
    MatchPairEntry, load_match_entries, sample_match_entry_round,
};
use studyfrog_service::match_pairs::{MatchFilter, MatchPairRequest, sample_match_round};
use studyfrog_service::schedule::apply_rating;
use studyfrog_service::session::open_vault;
use studyfrog_srs::params::params_default;
use studyfrog_store::schedule::{insert_review, save_mem_state};

mod dir;
mod sample_round_saturates_large_count_without_overflow_or_wrap;
