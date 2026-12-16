//! The session form: its data, edits, and the validated conversion to a calendar [`Session`].
//! Pure: no egui, no I/O.

mod build;
mod convert;
mod edit;
mod types;

pub use build::{form_from, form_new};
pub use convert::session_from_form;
pub use edit::apply_form_edit;
pub use types::{EndsKind, FormEdit, REMINDER_CHOICES, RepeatKind, SessionForm};
