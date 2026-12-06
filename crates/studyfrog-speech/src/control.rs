//! What the read-aloud control of a card shows (STORY-0272, criterion 6).
//!
//! A pure function of the model state and the audio output state, so the card can render it without a toolkit
//! dependency and the no-model case can be tested without a window. A missing model or output never raises an error:
//! the control is disabled with a message, and the card text stays readable.

use crate::model::ModelState;

/// Shown beside the disabled control when the voice model is not installed.
pub const MESSAGE_NO_MODEL: &str =
    "Read aloud needs the English voice model, which is not installed.";
/// Shown beside the disabled control when no audio output could be opened.
pub const MESSAGE_NO_OUTPUT: &str = "Read aloud needs an audio output, and none is available.";

/// Whether the read-aloud control is enabled, and if not, why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControlState {
    /// The model is installed and an output exists: the control can start a read.
    Enabled,
    /// The control is disabled; the message explains why and is shown in place of an error.
    Disabled(&'static str),
}

/// The control state for a card. The model is checked first: without it, no output is needed.
pub fn control_state(model: &ModelState, output_available: bool) -> ControlState {
    match (model, output_available) {
        (ModelState::Missing(_), _) => ControlState::Disabled(MESSAGE_NO_MODEL),
        (ModelState::Installed, false) => ControlState::Disabled(MESSAGE_NO_OUTPUT),
        (ModelState::Installed, true) => ControlState::Enabled,
    }
}
