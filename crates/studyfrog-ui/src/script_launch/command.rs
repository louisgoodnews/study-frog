use std::path::Path;
use std::time::Duration;

use studyfrog_config::paths::AppPaths;
use studyfrog_service::scripting::config::access_name;
use studyfrog_service::scripting::exec::ScriptRun;

use super::Launch;
use crate::script_client::lib_dir;

/// The program, arguments and environment of a run: `.py` scripts run with `python`, others are
/// started themselves (they must be executable).
pub fn command_for(paths: &AppPaths, python: &str, l: &Launch, socket: &Path) -> ScriptRun {
    let script = paths.scripts.join(&l.script);
    let path = script.display().to_string();
    let (program, mut args) = if l.script.ends_with(".py") {
        (python.to_owned(), vec![path])
    } else {
        (path, Vec::new())
    };
    args.extend(l.args.iter().cloned());
    let lib = lib_dir(&paths.scripts).display().to_string();
    let pythonpath = match std::env::var("PYTHONPATH") {
        Ok(old) if !old.is_empty() => format!("{lib}:{old}"),
        _ => lib,
    };
    let mut env = vec![
        ("STUDYFROG_SOCKET".to_owned(), socket.display().to_string()),
        (
            "STUDYFROG_HOME".to_owned(),
            paths.root.display().to_string(),
        ),
        ("STUDYFROG_JOB".to_owned(), l.job.clone()),
        (
            "STUDYFROG_ACCESS".to_owned(),
            access_name(l.access).to_owned(),
        ),
        ("PYTHONPATH".to_owned(), pythonpath),
        ("PYTHONUNBUFFERED".to_owned(), "1".to_owned()),
    ];
    env.extend(
        l.event
            .as_ref()
            .map(|e| ("STUDYFROG_EVENT".to_owned(), e.to_string())),
    );
    env.extend(
        std::env::current_exe()
            .ok()
            .map(|p| ("STUDYFROG_BIN".to_owned(), p.display().to_string())),
    );
    ScriptRun {
        program,
        args,
        cwd: paths.scripts.clone(),
        env,
        timeout: Duration::from_secs(l.timeout_secs),
    }
}
