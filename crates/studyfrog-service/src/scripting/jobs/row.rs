//! The job rows the editor shows: one per valid job, with its next run as seen at a given moment.

use studyfrog_core::time::UnixMs;

use crate::scripting::config::{Access, ScriptsConfig};
use studyfrog_core::civil::utc_to_local;

use super::next::{format_when, next_run};

/// One job as the editor shows and changes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobRow {
    /// Unique name.
    pub name: String,
    /// The script, relative to the scripts folder.
    pub script: String,
    /// Arguments after the script.
    pub args: Vec<String>,
    /// The schedule as written (empty: none).
    pub schedule: String,
    /// The lifecycle events that start it.
    pub on: Vec<String>,
    /// Seconds before it is killed.
    pub timeout_secs: u64,
    /// What its socket lets through.
    pub access: Access,
    /// Switched on.
    pub enabled: bool,
    /// When it next runs by the clock (`None`: no schedule, or switched off, or none within a year).
    pub next_run: Option<String>,
}

/// The jobs of a read configuration, each with its next run as seen at `now` in the zone of `offset_minutes`.
pub fn rows_of(cfg: &ScriptsConfig, now: UnixMs, offset_minutes: i32) -> Vec<JobRow> {
    let here = utc_to_local(now, offset_minutes);
    cfg.jobs
        .iter()
        .map(|j| JobRow {
            name: j.name.clone(),
            script: j.script.clone(),
            args: j.args.clone(),
            schedule: j
                .schedule
                .as_ref()
                .map(|(_, text)| text.clone())
                .unwrap_or_default(),
            on: j.on.clone(),
            timeout_secs: j.timeout_secs,
            access: j.access,
            enabled: j.enabled,
            next_run: j
                .schedule
                .as_ref()
                .filter(|_| j.enabled)
                .and_then(|(c, _)| next_run(c, here))
                .map(format_when),
        })
        .collect()
}
