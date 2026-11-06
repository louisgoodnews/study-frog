//! The control protocol: one JSON command per line in, one JSON reply per line out. Pure: parsing and
//! summaries only. The loop that performs the commands is in `control_run`.
//!
//! ```text
//! {"cmd":"open","path":"/home/me/vault"}   open a vault
//! {"cmd":"nav","screen":"settings"}         go to a screen (see SCREENS)
//! {"cmd":"state"}                           screen, vault, notice, open PDF
//! {"cmd":"logs","tail":20}                  last console log entries
//! {"cmd":"quit"}                            end the session
//! ```

use serde_json::{Value, json};

use crate::state::{Screen, State};

/// The screens a command can name, and the name of each.
pub const SCREENS: &[(&str, Screen)] = &[
    ("welcome", Screen::Welcome),
    ("home", Screen::Home),
    ("folders", Screen::Folders),
    ("items", Screen::Library),
    ("assistant", Screen::Agent),
    ("rehearse", Screen::Rehearse),
    ("settings", Screen::Settings),
    ("graph", Screen::Graph),
    ("calendar", Screen::Calendar),
    ("board", Screen::Board),
    ("achievements", Screen::Achievements),
    ("reports", Screen::Reports),
    ("diary", Screen::Diary),
    ("help", Screen::Help),
];

/// Logs returned when a command gives no `tail`.
pub const DEFAULT_TAIL: usize = 50;

/// One command of the protocol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Open and index a vault folder.
    Open(String),
    /// Show another screen.
    Nav(Screen),
    /// Reply with a summary of the state.
    State,
    /// Reply with the last `n` console log entries.
    Logs(usize),
    /// End the session.
    Quit,
}

/// The name of a screen in the protocol, or `editor` / `pdf` for the screens reached from others.
pub fn screen_name(screen: Screen) -> &'static str {
    SCREENS.iter().find(|(_, s)| *s == screen).map_or(
        if screen == Screen::Editor {
            "editor"
        } else {
            "pdf"
        },
        |(n, _)| n,
    )
}

fn field<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("the command needs a \"{key}\" text"))
}

/// Parse one line of the protocol.
pub fn parse(line: &str) -> Result<Command, String> {
    let v: Value = serde_json::from_str(line).map_err(|e| format!("not JSON: {e}"))?;
    match field(&v, "cmd")? {
        "open" => Ok(Command::Open(field(&v, "path")?.to_owned())),
        "nav" => {
            let name = field(&v, "screen")?;
            SCREENS
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, s)| Command::Nav(*s))
                .ok_or_else(|| format!("no screen named \"{name}\""))
        }
        "state" => Ok(Command::State),
        "logs" => {
            let tail = v
                .get("tail")
                .and_then(Value::as_u64)
                .map_or(DEFAULT_TAIL, |n| n as usize);
            Ok(Command::Logs(tail))
        }
        "quit" => Ok(Command::Quit),
        other => Err(format!("unknown command \"{other}\"")),
    }
}

/// A summary of the state a client needs to decide its next step.
pub fn state_json(state: &State) -> Value {
    json!({
        "screen": screen_name(state.screen),
        "vault": state.vault.as_ref().map(|v| json!({"root": v.root, "name": v.name})),
        "notice": state.notice.as_ref().map(|n| json!({
            "kind": match n.kind {
                crate::state::NoticeKind::Info => "info",
                crate::state::NoticeKind::Error => "error",
            },
            "text": n.text,
        })),
        "pdf": state.pdf.as_ref().map(|p| p.path.clone()),
    })
}

/// The log lines that are JSON objects, as an array. Lines that are not JSON are left out.
pub fn logs_json(lines: &[String]) -> Value {
    Value::Array(
        lines
            .iter()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_each_command() {
        assert_eq!(parse(r#"{"cmd":"state"}"#), Ok(Command::State));
        assert_eq!(parse(r#"{"cmd":"quit"}"#), Ok(Command::Quit));
        assert_eq!(
            parse(r#"{"cmd":"nav","screen":"settings"}"#),
            Ok(Command::Nav(Screen::Settings))
        );
        assert_eq!(
            parse(r#"{"cmd":"open","path":"/v"}"#),
            Ok(Command::Open("/v".to_owned()))
        );
        assert_eq!(parse(r#"{"cmd":"logs"}"#), Ok(Command::Logs(DEFAULT_TAIL)));
        assert_eq!(parse(r#"{"cmd":"logs","tail":3}"#), Ok(Command::Logs(3)));
    }

    #[test]
    fn rejects_bad_input_with_a_reason() {
        assert!(parse("nope").unwrap_err().contains("not JSON"));
        assert!(parse(r#"{"x":1}"#).unwrap_err().contains("\"cmd\""));
        assert!(
            parse(r#"{"cmd":"dance"}"#)
                .unwrap_err()
                .contains("unknown command")
        );
        assert!(
            parse(r#"{"cmd":"nav","screen":"moon"}"#)
                .unwrap_err()
                .contains("moon")
        );
    }

    #[test]
    fn every_listed_screen_has_its_name_back() {
        for (name, screen) in SCREENS {
            assert_eq!(screen_name(*screen), *name);
        }
    }

    #[test]
    fn logs_skip_lines_that_are_not_json() {
        let v = logs_json(&["{\"text\":\"a\"}".to_owned(), "garbage".to_owned()]);
        assert_eq!(v.as_array().map(Vec::len), Some(1));
    }
}
