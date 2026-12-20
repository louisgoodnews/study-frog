#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The navigation command refuses a screen that needs an open vault, so the answer is an error and not
//! an `ok` for a screen change that never happens. Welcome and Help open without a vault.

use studyfrog_ui::control_cmd::Command;
use studyfrog_ui::control_plan::plan_for;
use studyfrog_ui::msg::{Msg, MsgVault};
use studyfrog_ui::state::{Screen, State};

#[test]
fn a_vault_screen_without_a_vault_is_refused_with_a_reason() {
    let err = plan_for(&State::default(), &Command::Nav(Screen::Home)).unwrap_err();
    assert!(err.contains("needs an open vault"), "{err}");
}

#[test]
fn welcome_and_help_open_without_a_vault() {
    for screen in [Screen::Welcome, Screen::Help] {
        let plan = plan_for(&State::default(), &Command::Nav(screen)).unwrap();
        assert_eq!(plan, vec![vec![Msg::Vault(MsgVault::Navigate(screen))]]);
    }
}
