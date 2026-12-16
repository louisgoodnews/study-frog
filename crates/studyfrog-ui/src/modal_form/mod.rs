//! Small pure helpers of the create dialog's form.

mod form;
mod labels;
mod submit;

pub(crate) use form::{form_new, refresh_complexity};
pub use form::problem;
pub use labels::stack_labels;
pub(crate) use submit::{create_effect, toggled};
