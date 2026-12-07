use clap_complete::Shell;

use crate::completions::{BIN_NAME, script};

#[test]
fn bash_script_completes_the_installed_binary_name() {
    let outcome = script(Shell::Bash);
    assert!(outcome.text.contains(BIN_NAME));
    assert!(outcome.text.contains("complete"));
}

#[test]
fn script_data_names_the_shell() {
    let outcome = script(Shell::Zsh);
    assert_eq!(outcome.data["shell"], "zsh");
}
