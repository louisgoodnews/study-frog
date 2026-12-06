//! How a wizard step is shown: the current step, a done step, a skipped step or a pending one. Pure.

use super::{Installed, Step, Wizard, current};

/// How a step is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// The step the wizard is on.
    Current,
    /// Already set up.
    Done,
    /// The user skipped it.
    Skipped,
    /// Not yet visited and not set up.
    Pending,
}

/// How `step` is shown: the current step first, then done when already set up, then skipped, else pending.
pub fn status(step: Step, installed: &Installed, w: &Wizard) -> Status {
    if step == current(w) {
        Status::Current
    } else if satisfied(step, installed) {
        Status::Done
    } else if w.skipped.contains(&step) {
        Status::Skipped
    } else {
        Status::Pending
    }
}

/// Whether the caller reports `step` as already set up. The summary is never set up.
fn satisfied(step: Step, installed: &Installed) -> bool {
    match step {
        Step::Vault => installed.vault,
        Step::LocalModel => installed.local_model,
        Step::RemoteProvider => installed.remote_provider,
        Step::Minilm => installed.minilm,
        Step::Summary => false,
    }
}
