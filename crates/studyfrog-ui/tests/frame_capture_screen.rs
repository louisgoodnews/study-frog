//! Tests for the screen name the frame-time capture files a frame under (TASK-0376): the wizard has its own name
//! while it covers the screen, and every other screen keeps its control-protocol name.

use studyfrog_ui::control_state::{capture_screen, screen_name};
use studyfrog_ui::state::{Screen, State};

#[test]
fn a_screen_keeps_its_own_name_when_the_wizard_is_closed() {
    let state = State {
        screen: Screen::Rehearse,
        ..State::default()
    };
    assert!(!state.wizard.open);
    assert_eq!(capture_screen(&state), "rehearse");
    assert_eq!(capture_screen(&state), screen_name(Screen::Rehearse));
}

#[test]
fn an_open_wizard_is_filed_as_wizard_whatever_screen_is_below_it() {
    let mut state = State {
        screen: Screen::Settings,
        ..State::default()
    };
    state.wizard.open = true;
    assert_eq!(capture_screen(&state), "wizard");
}
