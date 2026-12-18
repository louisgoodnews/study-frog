use super::*;

/// One look at the clock: start the jobs due since the last look. Returns their names.
pub fn scheduler_step(
    r: &Runner,
    ticker: &mut Ticker,
    now_ms: i64,
    offset_minutes: i32,
) -> Vec<String> {
    if ticker.last_minute == Some(now_ms.div_euclid(60_000)) {
        return Vec::new();
    }
    let cfg = load_config(&r.paths.scripts);
    let names = tick(ticker, &cfg, now_ms, offset_minutes);
    for job in cfg.jobs.iter().filter(|j| names.contains(&j.name)) {
        start(r, &cfg.python, launch_of(job, None));
    }
    names
}

/// The jobs an event starts (not the job whose own end the event reports). Returns their names.
pub fn event_step(r: &Runner, event: &Value) -> Vec<String> {
    let kind = event.get("kind").and_then(Value::as_str).unwrap_or("");
    let own = event.pointer("/data/job").and_then(Value::as_str);
    let cfg = load_config(&r.paths.scripts);
    jobs_for_event(&cfg, kind)
        .into_iter()
        .filter(|j| Some(j.name.as_str()) != own)
        .filter(|j| start(r, &cfg.python, launch_of(j, Some(event.clone()))))
        .map(|j| j.name.clone())
        .collect()
}

/// Run the scheduler (looking every `wait`) and the event listener on threads of their own.
pub fn start_runner(r: &Runner, wait: fn()) {
    let events = subscribe(&r.bus);
    let er = r.clone();
    std::thread::spawn(move || {
        for event in events.iter() {
            event_step(&er, &event);
        }
    });
    let sr = r.clone();
    std::thread::spawn(move || {
        let mut ticker = Ticker::default();
        loop {
            let now = wall_ms();
            scheduler_step(&sr, &mut ticker, now, local_offset_minutes(UnixMs(now)));
            wait();
        }
    });
}

/// The jobs of `scripts.toml`, one per line, then what is wrong with the file.
pub fn list_text(p: &AppPaths) -> (String, bool) {
    let cfg = load_config(&p.scripts);
    let mut text = format!("{}\n", p.scripts.join("scripts.toml").display());
    for j in &cfg.jobs {
        let when = j
            .schedule
            .as_ref()
            .map(|(_, t)| format!("schedule \"{t}\""))
            .into_iter();
        let when: Vec<String> = when
            .chain((!j.on.is_empty()).then(|| format!("on {}", j.on.join(","))))
            .collect();
        let when = if when.is_empty() {
            "by hand".to_owned()
        } else {
            when.join(", ")
        };
        let off = if j.enabled { "" } else { " (off)" };
        text += &format!(
            "{}{off}: {} [{when}; {}; {} s]\n",
            j.name,
            j.script,
            access_name(j.access),
            j.timeout_secs
        );
    }
    for e in &cfg.errors {
        text += &format!("error: {e}\n");
    }
    (text, cfg.errors.is_empty())
}
