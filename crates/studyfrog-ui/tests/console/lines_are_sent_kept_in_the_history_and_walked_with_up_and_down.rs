use super::*;

#[test]
pub(super) fn lines_are_sent_kept_in_the_history_and_walked_with_up_and_down() {
    let mut c = ConsoleState::default();
    for line in ["state", "  ", "query type = card", "query type = card"] {
        apply_console(&mut c, ConsoleMsg::Edit(line.into()), 0.0);
        apply_console(&mut c, ConsoleMsg::Submit, 0.0);
    }
    assert_eq!(
        c.outbox,
        ["state", "query type = card", "query type = card"]
    );
    assert_eq!(
        c.history,
        ["state", "query type = card"],
        "blank and repeated lines are not kept twice"
    );
    apply_console(&mut c, ConsoleMsg::Older, 0.0);
    assert_eq!(c.input, "query type = card");
    apply_console(&mut c, ConsoleMsg::Older, 0.0);
    apply_console(&mut c, ConsoleMsg::Older, 0.0);
    assert_eq!(c.input, "state");
    apply_console(&mut c, ConsoleMsg::Newer, 0.0);
    assert_eq!(c.input, "query type = card");
    apply_console(&mut c, ConsoleMsg::Newer, 0.0);
    assert_eq!(c.input, "", "past the newest is an empty line");
    apply_console(&mut c, ConsoleMsg::Clear, 0.0);
    assert!(c.entries.is_empty());
}

#[test]
pub(super) fn answers_errors_events_and_script_output_become_entries() {
    let ok = entry_of(r#"{"id":1,"ok":true,"result":{"screen":"home"}}"#, 0.0);
    assert_eq!(ok.kind, EntryKind::Answer);
    assert!(ok.text.contains("\"screen\": \"home\""));
    let err = entry_of(r#"{"id":1,"ok":false,"error":"unknown command x"}"#, 0.0);
    assert_eq!(
        (err.kind, err.text.as_str()),
        (EntryKind::Error, "unknown command x")
    );
    let ev = entry_of(
        r#"{"event":"lifecycle","data":{"kind":"item_created","at_ms":1,"data":{"title":"T"}}}"#,
        0.0,
    );
    assert_eq!(ev.kind, EntryKind::Event);
    assert!(ev.text.starts_with("item_created {"), "{}", ev.text);
    let script = entry_of(
        r#"{"event":"lifecycle","data":{"kind":"script_finished","data":{"job":"health","ok":false,"code":2,"stdout":"checked 3","stderr":"boom"}}}"#,
        0.0,
    );
    assert_eq!(script.kind, EntryKind::Script);
    assert_eq!(script.text, "script health failed (exit code 2)");
    assert_eq!(entry_of("started health", 0.0).text, "started health");
}

#[test]
pub(super) fn script_stdout_and_stderr_each_get_their_own_stream_entry() {
    let mut c = ConsoleState::default();
    let line = r#"{"event":"lifecycle","data":{"kind":"script_finished","data":{"job":"err","ok":true,"code":0,"stdout":"out-line","stderr":"err-line"}}}"#;
    apply_console(&mut c, ConsoleMsg::Line(line.into()), 1.0);
    let got: Vec<(EntryKind, &str)> = c
        .entries
        .iter()
        .map(|e| (e.kind, e.text.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            (EntryKind::Script, "script err finished"),
            (EntryKind::Stdout, "out-line"),
            (EntryKind::Stderr, "err-line"),
        ],
        "stderr must not be merged into the stdout stream"
    );
}

#[test]
pub(super) fn the_screen_shows_the_transcript_and_sends_what_is_typed() {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Console)));
    apply(
        &mut m,
        Msg::Console(ConsoleMsg::Line(
            r#"{"id":1,"ok":false,"error":"refused here"}"#.into(),
        )),
    );
    let mut h = harness(m);
    h.run_steps(4);
    assert!(
        h.query_all_by_label("Console").count() >= 2,
        "the heading and the sidebar entry"
    );
    assert!(h.query_by_label_contains("refused here").is_some());
    h.get_by_label("Console command").focus();
    h.get_by_label("Console command").type_text("nav reports");
    h.run();
    h.key_press(eframe::egui::Key::Enter);
    h.run_steps(2);
    assert_eq!(h.state().0.state.console.outbox, ["nav reports"]);
    assert_eq!(
        h.state().0.state.console.entries.last().unwrap().text,
        "nav reports"
    );
}
