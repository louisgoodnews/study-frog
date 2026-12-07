use studyfrog_logging::LogConfig;

use crate::args::Command;
use crate::context::{Context, context_of};
use crate::dispatch::dispatch;
use crate::groups::{AppCommand, LogCommand};

fn context() -> Context {
    context_of(LogConfig::default())
}

#[test]
fn version_is_routed_to_the_version_command() {
    let outcome = dispatch(&Command::Version, &context()).expect("succeeds");
    assert!(outcome.text.starts_with("studyfrog-cli "));
}

#[test]
fn app_greet_is_routed_to_the_greeting() {
    let command = Command::App {
        command: AppCommand::Greet,
    };
    let outcome = dispatch(&command, &context()).expect("succeeds");
    assert_eq!(outcome.text, "Hello, world!");
}

#[test]
fn a_failing_command_returns_its_error() {
    let command = Command::Log {
        command: LogCommand::Parse {
            directives: "info,foo=loud".to_string(),
        },
    };
    assert!(dispatch(&command, &context()).is_err());
}
