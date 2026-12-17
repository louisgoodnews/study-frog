//! The data of the dialogs and toasts, and the small pure functions about it.

use studyfrog_service::create_more::{Created, NewKind};
use crate::state::VaultInfo;
pub use crate::modal_form::{problem, stack_labels};

mod modal;
mod createoutcome;

pub use modal::*;
pub use createoutcome::*;
