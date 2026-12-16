//! Import: writing a bundle into the vault after the dry run (`docs/specs/interchange.md`).

mod apply;
mod done;
mod item_doc;
mod reviews;
mod stacks;

pub use crate::xfer_plan::{ImportPlan, MAX_ITEMS, PlanLine, Policy, Verdict, counts, plan_import};
pub use apply::apply_import;
pub use done::ImportDone;
pub(crate) use stacks::ensure_stacks;
