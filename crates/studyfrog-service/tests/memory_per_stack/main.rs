#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0218: an item held by two stacks is remembered by each on its own (the owner's Flashcard 100 example: stack A
//! schedules it 5 weeks out, stack B 3 weeks).

#[path = "../common/mod.rs"]
mod common;
use common::{DAY, Env, NOW, build, drive, script, started};
use std::fs;
use studyfrog_core::memory::MemState;
use studyfrog_core::plan::plan_spaced;
use studyfrog_core::review::Rating::{Again, Good};
use studyfrog_core::scheduler::Scheduler;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_store::due_dates::load_dues_in;
use studyfrog_store::reindex::reindex;
use studyfrog_store::reviews::load_reviews_timed_in;
use studyfrog_store::schedule::{StoredMem, load_mem_state_in, save_mem_state_in};
use studyfrog_store::schedule_stacks::load_stack_schedules;

mod a;
mod an_item_new_in_one_selected_stack_is_still_queued_as_new;

use a::*;
