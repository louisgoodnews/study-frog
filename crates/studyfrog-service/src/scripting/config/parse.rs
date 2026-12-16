//! Parses the text of the scripts file into a config: the valid jobs, the errors and the interpreter.

use serde::Deserialize;

use super::consts::CONFIG_FILE;
use super::model::ScriptsConfig;
use super::raw::{RawFile, RawJob};
use super::validate::job_of;

/// Read the file's text; `events` are the lifecycle events a job may name.
pub fn parse_scripts_toml(text: &str, events: &[&str]) -> ScriptsConfig {
    let mut cfg = ScriptsConfig {
        python: "python3".into(),
        ..ScriptsConfig::default()
    };
    let file: RawFile = match toml::from_str(text) {
        Ok(f) => f,
        Err(e) => {
            cfg.errors.push(format!("{CONFIG_FILE}: {e}"));
            return cfg;
        }
    };
    cfg.python = file.python.unwrap_or(cfg.python);
    for (i, value) in file.job.into_iter().enumerate() {
        let job = RawJob::deserialize(value)
            .map_err(|e| e.to_string())
            .and_then(|raw| job_of(raw, events));
        match job {
            Ok(j) if cfg.jobs.iter().any(|o| o.name == j.name) => {
                cfg.errors
                    .push(format!("job {}: the name {} is used twice", i + 1, j.name))
            }
            Ok(j) => cfg.jobs.push(j),
            Err(e) => cfg.errors.push(format!("job {}: {e}", i + 1)),
        }
    }
    cfg
}
