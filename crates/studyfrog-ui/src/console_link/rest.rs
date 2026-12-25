use super::*;

/// A link to `ctx` (none: the Console can only say so) that already receives every lifecycle event.
pub fn link_new(
    ctx: Option<ConnCtx>,
    #[cfg(unix)] runner: Option<crate::script_runner::Runner>,
) -> ConsoleLink {
    let (tx, lines) = channel();
    let wake = ctx.as_ref().map(|c| c.wake.clone());
    let out: SharedOut = Arc::new(Mutex::new(Box::new(LineSink {
        tx,
        buf: Vec::new(),
        wake,
    })));
    let alive = Arc::new(AtomicBool::new(true));
    if let Some(c) = &ctx {
        let _ = answer(c, "subscribe", &out, &alive);
    }
    ConsoleLink {
        ctx,
        out,
        lines,
        alive,
        #[cfg(unix)]
        runner,
    }
}

/// Writes one line of console output to the link.
pub(in crate::console_link) fn say(link: &ConsoleLink, line: &str) {
    let _ = crate::control_logs::write_line(&link.out, line);
}

#[cfg(unix)]
/// Runs the console script with the given words through the runner when one is attached.
pub(in crate::console_link) fn script(link: &ConsoleLink, words: &[String]) {
    let Some(r) = &link.runner else {
        return say(link, &json!({"ok": false, "error": "scripts are not run in this window (no application home or no control socket)"}).to_string());
    };
    match words {
        [cmd, what, args @ ..] if cmd == "run" => {
            match crate::script_runner::run_named(r, what, args) {
                Ok(job) => say(
                    link,
                    &crate::view::help::tr_args("ui-misc-console-script-started", &[("job", &job)]),
                ),
                Err(e) => say(link, &json!({"ok": false, "error": e}).to_string()),
            }
        }
        [cmd] if cmd == "list" => say(link, &crate::script_runner::list_text(&r.paths).0),
        _ => say(
            link,
            &json!({"ok": false, "error": "script run JOB|FILE [ARGS] | script list"}).to_string(),
        ),
    }
}

#[cfg(not(unix))]
/// Reports that scripts are not available when no runner is attached.
pub(in crate::console_link) fn script(link: &ConsoleLink, _: &[String]) {
    say(
        link,
        &json!({"ok": false, "error": "scripts need a Unix system"}).to_string(),
    );
}

/// Send one typed line.
pub fn submit(link: &ConsoleLink, line: &str) {
    let words = crate::control_parse::tokenize(line).unwrap_or_default();
    if words.first().map(String::as_str) == Some("script") {
        return script(link, &words[1..]);
    }
    let Some(ctx) = link.ctx.clone() else {
        return say(link, &json!({"ok": false, "error": "the console needs the control protocol (start without --no-control)"}).to_string());
    };
    let (out, alive, line) = (link.out.clone(), link.alive.clone(), line.to_owned());
    std::thread::spawn(move || {
        let text = answer(&ctx, &line, &out, &alive);
        let _ = crate::control_logs::write_line(&out, &text);
    });
}

/// The lines that came back, as messages.
pub fn poll(link: &ConsoleLink) -> Vec<Msg> {
    link.lines
        .try_iter()
        .map(|l| Msg::Console(ConsoleMsg::Line(l)))
        .collect()
}
