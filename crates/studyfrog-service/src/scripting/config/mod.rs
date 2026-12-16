//! `<app home>/scripts/scripts.toml`: the jobs the runner knows. Each `[[job]]` names a script in
//! the scripts folder and when it runs (a cron `schedule`, lifecycle events in `on`, or only by hand),
//! its timeout and what its control socket lets through. Invalid entries are reported and left out.

mod consts;
mod model;
mod parse;
mod raw;
mod validate;

pub use consts::{CONFIG_FILE, DEFAULT_TIMEOUT_SECS, MAX_TIMEOUT_SECS};
pub use model::{Access, ScriptJob, ScriptsConfig, access_name};
pub use parse::parse_scripts_toml;
pub use validate::safe_script_path;
