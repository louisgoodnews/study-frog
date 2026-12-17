use super::*;

#[test]
pub(super) fn a_reply_that_does_not_parse_gives_the_fixed_fallback_task() {
    let (_d, s) = vault("task-fallback");
    let id = start(&s);
    let p = local();
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let log = RefCell::new(Vec::new());
    assign_task(
        &lecture,
        &mut answer(&log, "Sorry, I cannot write a task.".to_owned()),
        ids(5),
        Assignees::Solo(2),
    )
    .unwrap();
    // A task of the other mode is not usable either, so the fallback is used.
    assign_task(
        &lecture,
        &mut answer(&log, task_json("group")),
        ids(6),
        Assignees::Solo(2),
    )
    .unwrap();

    let assignments = stored(&s, id).assignments;
    assert_eq!(assignments.len(), 2);
    for a in &assignments {
        assert!(
            a.title.starts_with("Explain "),
            "fallback title: {}",
            a.title
        );
        assert!(a.prompt.contains("In your own words"));
        assert!(!a.rubric.is_empty());
        assert_eq!(a.kind, AssignmentKind::Solo { assignee: 2 });
    }
    assert_eq!(
        assignments[0].prompt, assignments[1].prompt,
        "the fallback is deterministic"
    );
}

#[test]
pub(super) fn two_tasks_are_stored_side_by_side_with_their_own_ids() {
    let (_d, s) = vault("task-two");
    let id = start(&s);
    let p = local();
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let log = RefCell::new(Vec::new());
    let first = assign_task(
        &lecture,
        &mut answer(&log, task_json("solo")),
        ids(7),
        Assignees::Solo(1),
    )
    .unwrap();
    let second = assign_task(
        &lecture,
        &mut answer(&log, task_json("group")),
        ids(8),
        Assignees::Groups { size: 2 },
    )
    .unwrap();
    assert_ne!(first, second);
    let assignments = stored(&s, id).assignments;
    let ids: Vec<_> = assignments.iter().map(|a| a.id).collect();
    assert_eq!(ids, [first, second]);
}

#[test]
pub(super) fn refused_assignees_and_providers_make_no_model_call_and_store_nothing() {
    let (_d, s) = vault("task-refused");
    let id = start(&s);
    let local_p = local();
    let remote_p = remote(false);
    let log = RefCell::new(Vec::new());
    let cases = [
        (&local_p, Assignees::Solo(0)),
        (&local_p, Assignees::Solo(9)),
        (&local_p, Assignees::Groups { size: 1 }),
        (&remote_p, Assignees::Solo(1)),
    ];
    for (provider, assignees) in cases {
        let lecture = Lecture {
            vault: &s,
            provider,
            id,
        };
        let err = assign_task(
            &lecture,
            &mut answer(&log, task_json("solo")),
            ids(9),
            assignees,
        )
        .unwrap_err();
        assert!(
            matches!(err, ServiceError::Invalid(_)),
            "{assignees:?}: {err:?}"
        );
    }
    assert!(
        log.borrow().is_empty(),
        "no text is sent for a refused request"
    );
    assert!(stored(&s, id).assignments.is_empty());
}

#[test]
pub(super) fn a_failed_model_call_stores_no_task() {
    let (_d, s) = vault("task-down");
    let id = start(&s);
    let p = local();
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let mut down = |_: &[PromptMessage]| -> Result<String, String> {
        Err("the model is not running".to_owned())
    };
    let err = assign_task(&lecture, &mut down, ids(10), Assignees::Solo(1)).unwrap_err();
    assert!(matches!(err, ServiceError::Io(_)), "{err:?}");
    assert!(stored(&s, id).assignments.is_empty());
}
