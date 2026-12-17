#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The learn-mode editor (STORY-0198): it lists and opens modes through effects, builds a graph from messages,
//! refuses to save a graph with reasons, and removing a node takes its wires with it.

use studyfrog_rehearsal::learn_graph::NodeKind;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::learn_editor::{LearnEffect, LearnMsg, update};
use studyfrog_ui::{modal::Modal, state::State};

mod send;
mod the_report_is_read_only_for_a_saved_mode_and_only_when_asked;
#[allow(unused_imports)]
use the_report_is_read_only_for_a_saved_mode_and_only_when_asked::*;

use send::*;
