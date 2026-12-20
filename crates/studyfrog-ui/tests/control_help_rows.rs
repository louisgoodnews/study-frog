#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The help document lists every command table once, and each row has a known class.
use studyfrog_ui::control_help::ollama::ROWS as OLLAMA_ROWS;
use studyfrog_ui::control_help::panels::ROWS as PANEL_ROWS;
use studyfrog_ui::control_help::screens::ROWS as SCREEN_ROWS;
use studyfrog_ui::control_help::session::ROWS as SESSION_ROWS;
use studyfrog_ui::control_help::trash::ROWS as TRASH_ROWS;
use studyfrog_ui::control_help::wizard::ROWS as WIZARD_ROWS;
use studyfrog_ui::control_help::{COMMANDS, help_json};

#[test]
fn help_lists_every_table_row_once_with_a_known_class() {
    let help = help_json();
    let rows = COMMANDS.len()
        + SCREEN_ROWS.len()
        + PANEL_ROWS.len()
        + OLLAMA_ROWS.len()
        + WIZARD_ROWS.len()
        + SESSION_ROWS.len()
        + TRASH_ROWS.len();
    assert_eq!(help["commands"].as_array().unwrap().len(), rows);
    assert!(
        COMMANDS
            .iter()
            .chain(SCREEN_ROWS)
            .chain(PANEL_ROWS)
            .chain(OLLAMA_ROWS)
            .chain(WIZARD_ROWS)
            .chain(SESSION_ROWS)
            .chain(TRASH_ROWS)
            .all(|(_, _, class)| ["read", "write", "destructive"].contains(class))
    );
}
