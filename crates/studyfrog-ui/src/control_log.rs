//! `log` over the control protocol (DEC-0048): `log show` lists the directives in force, `log set`
//! replaces them. The connection thread serves it, so it works while the window is busy.

use serde_json::{Value, json};
use studyfrog_logging::{LogHandle, Rule, Scope, current_rules, set_directives};

use crate::control_reply::{err_line, ok_line};

/// What `log` asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogCmd {
    /// The directives now in force.
    Show,
    /// Replace the rules with these directives, such as `info,studyfrog_ui::app=debug`.
    Set(String),
}

/// Reads the words after `log`: `show`, or `set <directives>` (one word, quoted when it has spaces).
///
/// # Errors
///
/// Returns the usage text when the words are not one of those forms.
pub fn parse(words: &[String]) -> Result<LogCmd, String> {
    const USAGE: &str = "log show | log set <directives>, e.g. log set \"info,studyfrog_ui=debug\"";
    match words {
        [first] if first == "show" => Ok(LogCmd::Show),
        [first, text] if first == "set" && !text.trim().is_empty() => Ok(LogCmd::Set(text.clone())),
        _ => Err(USAGE.to_owned()),
    }
}

/// The directives for `rules`, in the order they were written, as `log set` reads them.
#[must_use]
pub fn directives_text(rules: &[Rule]) -> String {
    rules.iter().map(rule_text).collect::<Vec<_>>().join(",")
}

/// One rule as a directive: a bare level for the application, `target=level` otherwise.
fn rule_text(rule: &Rule) -> String {
    let level = rule.level.to_string().to_ascii_lowercase();
    let target = match &rule.scope {
        Scope::Application => return level,
        Scope::Crate(name) | Scope::Module(name) => name.clone(),
        Scope::File(path) => format!("file:{path}"),
    };
    format!("{target}={level}")
}

/// The answer to a `log` request. `scoped` is true on a script's own socket, which may not change the
/// process-wide rules (DEC-0048); `handle` is `None` when logging did not start.
#[must_use]
pub fn log_reply(handle: Option<&LogHandle>, scoped: bool, id: &Value, cmd: &LogCmd) -> String {
    if scoped {
        return err_line(id, "log is not served on a script's socket");
    }
    let Some(handle) = handle else {
        return err_line(
            id,
            "logging did not start in this instance, so its levels cannot change",
        );
    };
    match cmd {
        LogCmd::Show => ok_line(id, shown(handle)),
        LogCmd::Set(text) => match set_directives(handle, text) {
            Ok(()) => ok_line(id, shown(handle)),
            Err(e) => err_line(id, &e.to_string()),
        },
    }
}

/// The rules now in force, as the answer of `log`.
fn shown(handle: &LogHandle) -> Value {
    json!({"directives": directives_text(&current_rules(handle))})
}
