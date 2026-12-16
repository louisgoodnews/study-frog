//! Checks one raw job entry and turns it into a valid job, or says why it cannot be used.

use crate::scripting::cron::parse_cron;

use super::consts::{DEFAULT_TIMEOUT_SECS, MAX_TIMEOUT_SECS};
use super::model::{Access, ScriptJob};
use super::raw::RawJob;

/// A script path inside the scripts folder: relative, no `..`, not empty.
pub fn safe_script_path(path: &str) -> bool {
    let p = std::path::Path::new(path);
    !path.trim().is_empty()
        && p.is_relative()
        && p.components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
}

/// The access level of an entry: `read` or `write`, or destructive when `allow_destructive` is set.
fn access_of(raw: &RawJob) -> Result<Access, String> {
    let base = match raw.access.as_deref().unwrap_or("read") {
        "read" => Access::Read,
        "write" => Access::Write,
        other => return Err(format!("access = \"{other}\" (read or write)")),
    };
    Ok(if raw.allow_destructive {
        Access::Destructive
    } else {
        base
    })
}

/// A valid job from a raw entry, given the lifecycle events the file may name; the error says what is wrong.
pub(super) fn job_of(raw: RawJob, events: &[&str]) -> Result<ScriptJob, String> {
    if raw.name.trim().is_empty() {
        return Err("a job needs a name".into());
    }
    if !safe_script_path(&raw.script) {
        return Err(format!(
            "script = \"{}\" must be a path inside the scripts folder",
            raw.script
        ));
    }
    if let Some(bad) = raw.on.iter().find(|e| !events.contains(&e.as_str())) {
        return Err(format!(
            "unknown event {bad} (one of {})",
            events.join(", ")
        ));
    }
    let timeout_secs = raw.timeout.unwrap_or(DEFAULT_TIMEOUT_SECS);
    if !(1..=MAX_TIMEOUT_SECS).contains(&timeout_secs) {
        return Err(format!(
            "timeout = {timeout_secs} (1 to {MAX_TIMEOUT_SECS} seconds)"
        ));
    }
    let schedule = match &raw.schedule {
        Some(text) => Some((parse_cron(text)?, text.clone())),
        None => None,
    };
    Ok(ScriptJob {
        access: access_of(&raw)?,
        name: raw.name,
        script: raw.script,
        args: raw.args,
        schedule,
        on: raw.on,
        timeout_secs,
        enabled: raw.enabled.unwrap_or(true),
    })
}
