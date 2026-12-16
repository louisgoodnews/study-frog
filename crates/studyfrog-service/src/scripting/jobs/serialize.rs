//! Turns the editor's job rows into the text of `scripts.toml`, the shape the file is written in.

use serde::Serialize;

use crate::scripting::config::Access;

use super::row::JobRow;

/// The top of the written file: the interpreter and the list of jobs.
#[derive(Serialize)]
struct FileOut<'a> {
    python: &'a str,
    job: Vec<JobOut>,
}

/// One `[[job]]` entry as it is written; empty optional fields are left out.
#[derive(Serialize)]
struct JobOut {
    name: String,
    script: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    args: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    schedule: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    on: Vec<String>,
    timeout: u64,
    access: &'static str,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    allow_destructive: bool,
    enabled: bool,
}

/// The file's text for these jobs. A destructive job is written as write access plus `allow_destructive`.
pub fn to_text(rows: &[JobRow], python: &str) -> Result<String, String> {
    let out = FileOut {
        python,
        job: rows
            .iter()
            .map(|r| JobOut {
                name: r.name.clone(),
                script: r.script.clone(),
                args: r.args.clone(),
                schedule: (!r.schedule.trim().is_empty()).then(|| r.schedule.trim().to_owned()),
                on: r.on.clone(),
                timeout: r.timeout_secs,
                access: match r.access {
                    Access::Read => "read",
                    Access::Write | Access::Destructive => "write",
                },
                allow_destructive: r.access == Access::Destructive,
                enabled: r.enabled,
            })
            .collect(),
    };
    toml::to_string(&out).map_err(|e| e.to_string())
}
