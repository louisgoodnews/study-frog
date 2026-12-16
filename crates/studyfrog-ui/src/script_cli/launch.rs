//! The launch a `studyfrog script run` asks for: a configured job or a script file, with the overrides applied.

use std::path::Path;

use studyfrog_config::paths::AppPaths;
use studyfrog_service::scripting::config::{Access, DEFAULT_TIMEOUT_SECS};
use studyfrog_service::scripting::due::find_job;

use super::args::RunArgs;
use crate::script_launch::Launch;
use crate::script_runner::{launch_of, load_config};

/// The run `a` asks for: a configured job (its access and timeout unless overridden) or a file
/// (relative to the current folder when it is there, else to the scripts folder; write access).
pub fn launch_for(p: &AppPaths, a: &RunArgs) -> Launch {
    let cfg = load_config(&p.scripts);
    let mut l = match find_job(&cfg, &a.what) {
        Some(job) => launch_of(job, None),
        None => {
            let here = Path::new(&a.what);
            let script = if here.is_file() {
                std::fs::canonicalize(here)
                    .map_or_else(|_| a.what.clone(), |x| x.display().to_string())
            } else {
                a.what.clone()
            };
            Launch {
                job: here
                    .file_name()
                    .map_or(a.what.clone(), |n| n.to_string_lossy().into_owned()),
                script,
                args: Vec::new(),
                access: Access::Write,
                timeout_secs: DEFAULT_TIMEOUT_SECS,
                event: None,
            }
        }
    };
    l.access = a.access.unwrap_or(l.access);
    l.timeout_secs = a.timeout.unwrap_or(l.timeout_secs);
    if !a.args.is_empty() {
        l.args.clone_from(&a.args);
    }
    l
}
