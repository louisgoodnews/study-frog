use super::*;

/// The learn-mode editor with a mode open and one point left to fix (`--screenshot learn-editor`).
pub fn learn_editor_demo(model: &mut Model) {
    use studyfrog_rehearsal::learn_graph::{Edge, LearnGraph, Node, NodeKind};
    let node = |id: &str, kind, label: &str| Node {
        id: id.into(),
        kind,
        label: label.into(),
    };
    let graph = LearnGraph {
        name: "Interleave two decks".into(),
        nodes: vec![
            node("n1", NodeKind::Start, "start"),
            node("n2", NodeKind::Present, "show a card from deck A or B"),
            node("n3", NodeKind::Rate, "rate"),
            node("n4", NodeKind::Branch, "pick the next deck"),
            node("n5", NodeKind::Stop, "end"),
        ],
        edges: vec![
            Edge {
                from: "n1".into(),
                to: "n2".into(),
                when: None,
            },
            Edge {
                from: "n2".into(),
                to: "n3".into(),
                when: None,
            },
            Edge {
                from: "n3".into(),
                to: "n4".into(),
                when: None,
            },
            Edge {
                from: "n4".into(),
                to: "n2".into(),
                when: Some("again".into()),
            },
        ],
    };
    let mut e = crate::learn_editor::new_editor();
    e.modes = vec![
        "interleave-two-decks.toml".into(),
        "spacing-test.toml".into(),
    ];
    e.file = Some("interleave-two-decks.toml".into());
    e.graph = graph;
    e.reasons = vec!["the branch n4 needs a default way on".into()];
    e.report = Some(studyfrog_store::learn_report::ModeReport {
        mode_id: "interleave-two-decks".into(),
        runs: 4,
        finished: 3,
        items: 27,
        visits: vec![("n2".into(), 61), ("n3".into(), 61), ("n4".into(), 61)],
        ratings: vec![
            ("again".into(), 14),
            ("easy".into(), 12),
            ("good".into(), 25),
            ("hard".into(), 10),
        ],
        branches: vec![("again".into(), 14), ("default".into(), 47)],
    });
    model.state.screen = Screen::Rehearse;
    model.state.modal = Some(crate::modal::Modal::LearnEditor(Box::new(e)));
}

/// The job editor with three jobs: one on a schedule, one on an event, one switched off (`--screenshot script-jobs`).
pub fn script_jobs_demo(model: &mut Model) {
    use studyfrog_service::scripting::config::Access;
    use studyfrog_service::scripting::jobs::JobRow;
    let row = |name: &str, schedule: &str, on: &[&str], enabled: bool, next: Option<&str>| JobRow {
        name: name.into(),
        script: format!("{name}.py"),
        args: Vec::new(),
        schedule: schedule.into(),
        on: on.iter().map(|s| (*s).to_owned()).collect(),
        timeout_secs: 60,
        access: Access::Read,
        enabled,
        next_run: next.map(str::to_owned),
    };
    let e = crate::console_ui::jobs::JobsEditor {
        rows: vec![
            row(
                "morning-backup",
                "0 8 * * mon-fri",
                &[],
                true,
                Some("2027-03-01 08:00"),
            ),
            row("tag-new-cards", "", &["item_created"], true, None),
            row("weekly-report", "0 9 * * 1", &[], false, None),
        ],
        errors: vec!["job 4: unknown event vault_closing".into()],
        python: "python3".into(),
        scripts: vec!["morning-backup.py".into(), "tag-new-cards.py".into()],
        selected: Some(0),
        history: vec!["[12:00] script morning-backup finished".into()],
        adhoc_script: "morning-backup.py".into(),
        adhoc_args: String::new(),
        new_name: String::new(),
        new_script: String::new(),
        dirty: true,
        notice: None,
    };
    model.state.screen = Screen::Console;
    model.state.modal = Some(crate::modal::Modal::ScriptJobs(Box::new(e)));
}

/// ScriptStudio with a FrogScript file open: keywords, a built-in, a comment, a bracket at the cursor and a parse error
/// (`--screenshot studio-code`).
pub fn studio_code_demo(model: &mut Model) {
    // A valid pipeline, a comment, and a call whose bracket is not closed: the error is on line 4.
    let code = "# FrogScript Study Automation\ncards = from stack * | where type \"card\"  # cards due today\nlog_info(\"Inspecting items\")\nprint(len(cards)\n";
    crate::script_studio::new_tab(&mut model.state.console.studio, Some("demo.frog"));
    let idx = model.state.console.studio.active_tab;
    model.state.console.studio.tabs[idx].content = code.to_owned();
    model.state.console.studio.expanded = true;
    model.state.screen = Screen::Console;
}
