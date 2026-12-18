//! The contrastive drill in the window (STORY-0111, `docs/specs/contrastive-drill.md`): match each prompt to
//! its answer among the shuffled answers, see them side by side with what sets each apart, and keep the
//! distinction. Pure; edits the owned state in place.

use studyfrog_core::uid::Uid;
use studyfrog_service::contrast::{CONTRAST_SIZE, ContrastItem, ContrastSaved, ContrastTarget};
use crate::effect::Effect;
use crate::recall_types::{RecallEffect, RecallMsg};
use crate::recall_ui::{effect, notice};
use crate::state::{NoticeKind, State};

mod model;
mod update;

pub use model::*;
pub use update::*;
