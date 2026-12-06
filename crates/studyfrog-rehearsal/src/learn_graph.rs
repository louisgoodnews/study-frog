//! Learn modes drawn as graphs (STORY-0198): the nodes and wires of a custom learn mode, and the rules that
//! refuse a graph that cannot run. Pure: no files and no screen. The first version allows linear and
//! branching graphs; a loop needs a stop rule (a stop node, or a branch that can leave the loop).

mod check;
mod conditions;
mod types;

pub use crate::learn_refusal::{Refusal, reason};
pub use check::check;
pub use types::{CONDITIONS, Edge, LearnGraph, Node, NodeKind};
