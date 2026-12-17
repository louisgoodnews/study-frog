use super::*;

#[test]
pub(super) fn diary_entries_and_sessions_are_staged_and_then_applied() {
    let vault = sample_vault("mcp-diary-plan");
    let mut c = ctx(&vault.path);
    let p = McpPolicy::default();
    let diary = call(
        &mut c,
        p,
        "diary_log_entry",
        json!({"date": "2026-11-07", "body": "Verbs went well.", "study_minutes": 30, "ratings": {"focus": 4, "understanding": 5}}),
    );
    assert!(diary["staged"].is_string(), "{diary}");
    let bad = call(
        &mut c,
        p,
        "diary_log_entry",
        json!({"date": "2026-11-07", "ratings": {"focus": 9}}),
    );
    assert!(bad.as_str().unwrap().contains("1 to 5"));
    let plan = call(
        &mut c,
        p,
        "calendar_plan_session",
        json!({"title": "French drill", "date": "2026-11-09", "start": "18:30", "duration_minutes": 45, "stack": "French"}),
    );
    assert!(plan["staged"].is_string(), "{plan}");
    let late = call(
        &mut c,
        p,
        "calendar_plan_session",
        json!({"title": "x", "date": "2026-11-09", "start": "25:00", "duration_minutes": 5}),
    );
    assert!(late.as_str().unwrap().contains("HH:MM"));
    assert!(
        !vault.path.join("diary").exists(),
        "staging writes no diary file"
    );
    for staged in list_staged(&c.session).unwrap() {
        let done = apply_changes(
            &mut c.session,
            &staged.proposal.changes,
            ids(),
            studyfrog_core::time::UnixMs(now()),
        );
        assert_eq!(done.failed, Vec::<String>::new());
    }
    let day = content(&read(&mut c, "studyfrog://diary/2026-11-07"), 0);
    assert_eq!(day["entries"][0]["ratings"]["understanding"], 5);
    assert_eq!(day["entries"][0]["study_minutes"], 30);
    let sessions = studyfrog_service::planning::list_sessions(&c.session).unwrap();
    assert_eq!(sessions.len(), 1);
    assert_eq!(
        (sessions[0].start.minute, sessions[0].duration_min),
        (18 * 60 + 30, 45)
    );
    assert!(sessions[0].stack.is_some());
}

#[test]
pub(super) fn inline_cards_of_a_note_are_proposed_once() {
    let vault = sample_vault("mcp-inline");
    std::fs::write(
        vault.path.join("french/c.md"),
        format!(
            "---\nid: {}\nkind: note\ntitle: C\n---\n# Words\n- chat :: cat\n```\nfake :: no\n```\nQ: dog?\nA: chien\n??: Why learn French?\nA: To speak it.\n",
            format_ulid(Uid(12))
        ),
    )
    .unwrap();
    let mut c = ctx(&vault.path);
    let first = call(
        &mut c,
        ALLOW_WRITE,
        "note_extract_inline_cards",
        json!({"note": format_ulid(Uid(12))}),
    );
    assert_eq!(
        first["applied"]["created"], 3,
        "two cards and a question, not the code: {first}"
    );
    let again = call(
        &mut c,
        ALLOW_WRITE,
        "note_extract_inline_cards",
        json!({"note": format_ulid(Uid(12))}),
    );
    assert_eq!(again["already_there"], 3, "{again}");
    let not_note = call(
        &mut c,
        ALLOW_WRITE,
        "note_extract_inline_cards",
        json!({"note": format_ulid(Uid(10))}),
    );
    assert!(not_note.as_str().unwrap().contains("not a note"));
}
