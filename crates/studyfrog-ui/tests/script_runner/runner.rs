use super::*;

pub(super) fn runner(label: &str, config: &str) -> (Runner, TempDir) {
    let home = temp_dir(label);
    let paths = app_paths(&home.path);
    std::fs::create_dir_all(&paths.scripts).unwrap();
    std::fs::write(paths.scripts.join("scripts.toml"), config).unwrap();
    let script = paths.scripts.join("touch.sh");
    std::fs::write(
        &script,
        "#!/bin/sh\necho \"$STUDYFROG_JOB\" >> \"$STUDYFROG_HOME/ran.txt\"\nsleep \"${1:-0}\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let (inbox, _jobs) = channel();
    let mut ctx = conn_ctx(inbox, &paths.logs, || {});
    ctx.events = Some(bus_new());
    let r = Runner {
        paths,
        ctx,
        bus: bus_new(),
        running: Arc::default(),
        pause: child_pause,
    };
    (r, home)
}

pub(super) fn ran(home: &TempDir, lines: usize) -> Vec<String> {
    let path = home.path.join("ran.txt");
    for _ in 0..300 {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        if text.lines().count() >= lines {
            return text.lines().map(str::to_owned).collect();
        }
        child_pause();
    }
    std::fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

pub(super) fn ms(h: u16, m: u16, offset: i32) -> i64 {
    let t = LocalTime {
        date: date_new(2026, 11, 9).unwrap(),
        minute: h * 60 + m,
    };
    local_to_utc(t, offset).0
}

#[test]
pub(super) fn a_scheduled_job_starts_in_its_minute_once() {
    let (r, home) = runner(
        "run-sched",
        "[[job]]\nname = \"morning\"\nscript = \"touch.sh\"\nschedule = \"30 7 * * *\"\n",
    );
    let mut t = Ticker::default();
    assert!(scheduler_step(&r, &mut t, ms(7, 29, 120), 120).is_empty());
    assert_eq!(
        scheduler_step(&r, &mut t, ms(7, 30, 120) + 1_000, 120),
        ["morning"]
    );
    assert!(scheduler_step(&r, &mut t, ms(7, 30, 120) + 30_000, 120).is_empty());
    assert_eq!(ran(&home, 1), ["morning"]);
    let log = ran(&home, 1);
    assert_eq!(log.len(), 1, "started once");
}

#[test]
pub(super) fn events_start_bound_jobs_but_not_the_job_whose_end_they_report() {
    let cfg = "[[job]]\nname = \"after\"\nscript = \"touch.sh\"\non = [\"script_finished\", \"item_created\"]\n";
    let (r, home) = runner("run-event", cfg);
    let own = json!({"kind": "script_finished", "data": {"job": "after"}});
    assert!(event_step(&r, &own).is_empty(), "no loop on its own end");
    assert!(event_step(&r, &json!({"kind": "item_saved", "data": {}})).is_empty());
    assert_eq!(
        event_step(&r, &json!({"kind": "item_created", "data": {}})),
        ["after"]
    );
    assert_eq!(ran(&home, 1), ["after"]);
}

#[test]
pub(super) fn a_job_still_running_is_not_started_again() {
    let (r, home) = runner("run-busy", "");
    let slow = Launch {
        job: "slow".into(),
        script: "touch.sh".into(),
        args: vec!["1".into()],
        access: Access::Read,
        timeout_secs: 10,
        event: None,
    };
    assert!(start(&r, "python3", slow.clone()));
    assert!(
        !start(&r, "python3", slow.clone()),
        "the first run is still going"
    );
    assert_eq!(ran(&home, 1), ["slow"]);
}
