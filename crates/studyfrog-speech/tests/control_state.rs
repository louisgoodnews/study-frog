//! Read-aloud control state (STORY-0272, criterion 6): a missing model or output disables the control with a message
//! and never produces an error value.

use studyfrog_speech::ModelState;
use studyfrog_speech::control::{ControlState, MESSAGE_NO_MODEL, MESSAGE_NO_OUTPUT, control_state};

#[test]
fn enabled_when_model_and_output_are_present() {
    assert_eq!(
        control_state(&ModelState::Installed, true),
        ControlState::Enabled
    );
}

#[test]
fn missing_model_disables_with_message_even_without_output() {
    let missing = ModelState::Missing("model.onnx".to_string());
    assert_eq!(
        control_state(&missing, true),
        ControlState::Disabled(MESSAGE_NO_MODEL)
    );
    assert_eq!(
        control_state(&missing, false),
        ControlState::Disabled(MESSAGE_NO_MODEL)
    );
}

#[test]
fn missing_output_disables_with_message() {
    assert_eq!(
        control_state(&ModelState::Installed, false),
        ControlState::Disabled(MESSAGE_NO_OUTPUT)
    );
}
