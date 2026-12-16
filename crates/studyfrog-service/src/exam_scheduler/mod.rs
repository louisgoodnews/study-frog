//! Application service for the Exam Scheduler (EPIC-076): target resolution, window estimation,
//! schedule generation, re-balancing, and persistence.

mod preview;
mod rebalance;
mod saved;
mod targets;
mod window;

pub use preview::{preview_exam_plan, save_and_apply_exam_plan};
pub use rebalance::rebalance_and_save_exam_plan;
pub use saved::{delete_vault_exam_plan, list_vault_exam_plans};
pub use targets::resolve_target_items;
pub use window::estimate_exam_window;
