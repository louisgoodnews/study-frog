#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Unit tests for priority-based queue ordering and session budget slicing.

use studyfrog_core::memory::MemState;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::priority::Priority;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::queue::candidate::Candidate;
use studyfrog_service::priority_queue::{
    build_priority_queue, candidate_familiarity, candidate_retrievability, is_due_or_new,
    priority_to_f64,
};
use studyfrog_srs::params::params_default;
use studyfrog_srs::priority_slice::PriorityWeights;

mod build_priority_queue_filters_non_due_and_slices_budget;
mod now;

use now::*;
