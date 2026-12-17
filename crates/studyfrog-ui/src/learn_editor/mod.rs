//! The learn-mode editor (STORY-0198): a form to list the stored modes, open one, add and remove nodes and wires,
//! see why the mode cannot be saved yet, and save it. Pure: the files are read and written by effects.

use studyfrog_rehearsal::learn_graph::{LearnGraph, NodeKind};
use studyfrog_service::learn_mode_store::Layout;
pub mod edit;
use crate::effect::Effect;
use crate::modal::Modal;
use crate::state::State;
/// Starting a learn-mode graph editor.
mod start;
use start::start;
use start::started;

mod kinds;
mod learnmsg;

pub use kinds::*;
pub use learnmsg::*;
