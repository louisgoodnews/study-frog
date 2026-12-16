//! The run setup form: its data, the validated conversion to a [`RunPlan`], presets and edits.
//! Pure: no egui, no I/O.

mod edit;
mod plan;
mod types;

pub use edit::apply_edit;
pub use plan::{form_for_preset, plan_from_form};
pub use types::{Preset, SetupEdit, SetupForm};
