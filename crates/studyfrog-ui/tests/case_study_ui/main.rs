#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The case-study rehearsal (STORY-0181): opening a stack's cases, checking an answer against the
//! rubric, moving on, and what the view shows.

use common::views::{harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::case_study::CaseStudyItem;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::effect::EffectAssistant;
use studyfrog_ui::effect::EffectBrowse;
use studyfrog_ui::setup::case::{CaseMsg, CaseUi, update};
use studyfrog_ui::state::{Selection, State};
#[path = "../common/mod.rs"]
mod common;

mod case;
mod the_view_shows_the_case_and_the_evaluation;
#[allow(unused_imports)]
use the_view_shows_the_case_and_the_evaluation::*;

use case::*;
