#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Console's `script run` and `script list` go to the runner, and their output comes back (STORY-0133).
#![cfg(unix)]

mod common;
mod control_common;

use control_common::*;
use studyfrog_ui::console_link::{link_new, poll, submit};
use studyfrog_ui::console_ui::lines::entries_of;
use studyfrog_ui::console_ui::{ConsoleMsg, EntryKind};
use studyfrog_ui::control_events::bus_new;
use studyfrog_ui::msg::Msg;

#[test]
fn script_run_and_script_list_go_to_the_runner_and_its_output_comes_back() {
    use studyfrog_ui::script_runner::{Runner, child_pause};
    let (home, logs) = (temp_dir("console-script"), temp_dir("console-script-logs"));
    let paths = studyfrog_config::paths::app_paths(&home.path);
    std::fs::create_dir_all(&paths.scripts).unwrap();
    let script = paths.scripts.join("hello.sh");
    std::fs::write(&script, "#!/bin/sh\necho hello from $STUDYFROG_JOB\n").unwrap();
    std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let bus = bus_new();
    let (inbox, _jobs) = channel();
    let mut ctx = conn_ctx(inbox, &logs.path, || {});
    ctx.events = Some(bus.clone());
    let runner = Runner {
        paths,
        ctx: ctx.clone(),
        bus,
        running: Arc::default(),
        pause: child_pause,
    };
    let link = link_new(Some(ctx), Some(runner));
    submit(&link, "script run hello.sh");
    submit(&link, "script run nothing.sh");
    submit(&link, "script list");
    let mut texts = Vec::new();
    for _ in 0..300 {
        texts.extend(poll(&link).into_iter().flat_map(|m| match m {
            Msg::Console(ConsoleMsg::Line(l)) => entries_of(&l, 0.0),
            other => panic!("{other:?}"),
        }));
        if texts.iter().any(|e| e.text.contains("hello from hello.sh")) {
            break;
        }
        child_pause();
    }
    let all = texts
        .iter()
        .map(|e| e.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(all.contains("started hello.sh"), "{all}");
    assert!(all.contains("no job or script nothing.sh"), "{all}");
    assert!(
        all.contains("scripts.toml"),
        "the list names the file: {all}"
    );
    assert!(all.contains("script hello.sh finished"), "{all}");
    assert!(
        texts
            .iter()
            .any(|e| e.kind == EntryKind::Stdout && e.text == "hello from hello.sh"),
        "the script's stdout is its own stdout entry: {all}"
    );
}
