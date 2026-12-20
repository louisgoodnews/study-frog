//! The program that opens a folder or a file, per operating system (EPIC-090): one table, tested on
//! every platform.

use studyfrog_app::picker::{opener_for, opener_program};

#[test]
fn each_operating_system_has_its_own_opener() {
    assert_eq!(opener_for("macos"), "open");
    assert_eq!(opener_for("windows"), "explorer");
    assert_eq!(opener_for("linux"), "xdg-open");
    assert_eq!(opener_for("freebsd"), "xdg-open");
}

#[test]
fn the_running_system_uses_its_row_of_the_table() {
    assert_eq!(opener_program(), opener_for(std::env::consts::OS));
}
