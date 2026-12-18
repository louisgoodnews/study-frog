use super::*;

/// What the runner works with. Cloned into each of its threads.
#[derive(Clone)]
pub struct Runner {
    /// The application's directories (`scripts/`, `logs/`, `run/`).
    pub paths: AppPaths,
    /// Requests of the scripts go into this instance.
    pub ctx: ConnCtx,
    /// Lifecycle events: listened to, and `script_finished` published.
    pub bus: EventBus,
    /// Jobs running now.
    pub running: Arc<Mutex<HashSet<String>>>,
    /// The pause between looks at a child process.
    pub pause: fn(),
}

/// `scripts.toml` in `scripts`; no file is no jobs.
pub fn load_config(scripts: &Path) -> ScriptsConfig {
    match std::fs::read_to_string(scripts.join(CONFIG_FILE)) {
        Ok(text) => parse_scripts_toml(&text, EVENT_KINDS),
        Err(_) => parse_scripts_toml("", EVENT_KINDS),
    }
}

/// The pause between looks at a running script (20 ms).
pub fn child_pause() {
    let (_tx, rx) = std::sync::mpsc::channel::<()>();
    let _ = rx.recv_timeout(std::time::Duration::from_millis(20));
}

/// The wall clock in Unix milliseconds.
pub fn wall_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0))
}

/// The run of a configured job.
pub fn launch_of(job: &ScriptJob, event: Option<Value>) -> Launch {
    Launch {
        job: job.name.clone(),
        script: job.script.clone(),
        args: job.args.clone(),
        access: job.access,
        timeout_secs: job.timeout_secs,
        event,
    }
}

/// Start `l` on a thread of its own unless a run of the same job is going on; whether it started.
pub fn start(r: &Runner, python: &str, l: Launch) -> bool {
    let Ok(mut running) = r.running.lock() else {
        return false;
    };
    if !running.insert(l.job.clone()) {
        return false;
    }
    drop(running);
    let (r, python) = (r.clone(), python.to_owned());
    std::thread::spawn(move || {
        let route = Route::Instance(r.ctx.clone());
        let o = launch(&r.paths, &python, &l, &route, &r.pause, wall_ms());
        if let Ok(mut running) = r.running.lock() {
            running.remove(&l.job);
        }
        publish(&r.bus, &[finished_event(&l.job, &o)], wall_ms());
    });
    true
}

/// The run a typed `script run WHAT [ARGS]` asks for. A job's own name runs the job under that name.
/// A script that a job uses is run under the name typed, the file's name, with that job's access and
/// timeout; a script file of its own (`is_file`) runs with write access. `None` when there is neither.
pub fn resolve_run(
    cfg: &ScriptsConfig,
    what: &str,
    args: &[String],
    is_file: bool,
) -> Option<Launch> {
    if let Some(job) = find_job(cfg, what) {
        let name = if job.name == what {
            job.name.clone()
        } else {
            what.to_owned()
        };
        let args = if args.is_empty() {
            job.args.clone()
        } else {
            args.to_vec()
        };
        return Some(Launch {
            job: name,
            args,
            ..launch_of(job, None)
        });
    }
    is_file.then(|| Launch {
        job: what.to_owned(),
        script: what.to_owned(),
        args: args.to_vec(),
        access: Access::Write,
        timeout_secs: DEFAULT_TIMEOUT_SECS,
        event: None,
    })
}

/// Start the job named `what` (or whose script is `what`), else the script file `what` in the scripts
/// folder with write access; what was started, or why not.
pub fn run_named(r: &Runner, what: &str, args: &[String]) -> Result<String, String> {
    let cfg = load_config(&r.paths.scripts);
    let is_file = r.paths.scripts.join(what).is_file()
        && studyfrog_service::scripting::config::safe_script_path(what);
    let Some(l) = resolve_run(&cfg, what, args, is_file) else {
        return Err(format!(
            "no job or script {what} in {}",
            r.paths.scripts.display()
        ));
    };
    let name = l.job.clone();
    if start(r, &cfg.python, l) {
        Ok(name)
    } else {
        Err(format!("{name} is still running"))
    }
}
