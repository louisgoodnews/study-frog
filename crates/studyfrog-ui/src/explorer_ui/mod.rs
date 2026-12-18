//! The performance explorer on the reports screen: what is shown and how it changes. Pure.

use crate::effect::EffectReports;
use studyfrog_service::explore::{Explorer, Period, Scope};
use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, State};

mod reporttab;
mod apply;

pub use reporttab::*;
pub use apply::*;
