//! The link graph screen: state and update logic. Pure; the layout engine is `studyfrog-graph`.

use crate::msg::MsgBrowse;
use crate::msg::MsgGraph;
use studyfrog_core::uid::Uid;
use studyfrog_graph::layout::{Layout, layout_new, layout_step};
use studyfrog_graph::params::{Params, params_default};
use studyfrog_graph::view::{View, project, view_fit};
use studyfrog_store::overview::LinkGraph;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::{Notice, NoticeKind, State};

mod steps_per_frame;
mod frame;

pub use steps_per_frame::*;
pub(super) use frame::*;
