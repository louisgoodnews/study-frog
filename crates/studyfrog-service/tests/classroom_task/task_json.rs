use super::*;

/// The teacher's JSON reply for a task of `mode`.
pub(super) fn task_json(mode: &str) -> String {
    format!(
        r#"{{"title": "Cell walls", "prompt": "Say what a cell wall does.", "mode": "{mode}", "rubric": ["Names the function", "Gives an example"]}}"#
    )
}

pub(super) fn ids(random: u8) -> IdSource {
    IdSource {
        now_ms: 1_000,
        random: [random; 10],
    }
}

/// A fake model that logs each prompt (system then user) and always gives `reply`.
pub(super) fn answer<'a>(
    log: &'a RefCell<Vec<String>>,
    reply: String,
) -> impl FnMut(&[PromptMessage]) -> Result<String, String> + 'a {
    move |messages| {
        log.borrow_mut()
            .push(format!("{}\n{}", messages[0].content, messages[1].content));
        Ok(reply.clone())
    }
}

#[test]
pub(super) fn a_solo_task_is_grounded_in_the_material_and_stored_with_its_rubric() {
    let (_d, s) = vault("task-solo");
    let id = start(&s);
    let p = local();
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let log = RefCell::new(Vec::new());
    let task = assign_task(
        &lecture,
        &mut answer(&log, task_json("solo")),
        ids(3),
        Assignees::Solo(1),
    )
    .unwrap();

    let prompts = log.borrow();
    assert!(prompts[0].contains("One student will work on it alone"));
    assert!(
        prompts[0].contains("Mitochondria"),
        "the task follows the current segment"
    );
    let assignments = stored(&s, id).assignments;
    assert_eq!(assignments.len(), 1);
    let a = &assignments[0];
    assert_eq!(a.id, task);
    assert_eq!(a.title, "Cell walls");
    assert_eq!(a.prompt, "Say what a cell wall does.");
    assert_eq!(a.rubric, ["Names the function", "Gives an example"]);
    assert_eq!(a.kind, AssignmentKind::Solo { assignee: 1 });
}

#[test]
pub(super) fn a_group_task_puts_the_user_and_the_students_into_a_stored_group() {
    let (_d, s) = vault("task-group");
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
        &mut answer(&log, task_json("group")),
        ids(4),
        Assignees::Groups { size: 2 },
    )
    .unwrap();

    let stored_task = stored(&s, id).assignments.remove(0);
    let AssignmentKind::Group { groups } = stored_task.kind else {
        panic!("a group task is stored as a group");
    };
    assert_eq!(
        groups.len(),
        1,
        "three students with size two make one group"
    );
    assert_eq!(groups[0].name, "Group 1");
    assert_eq!(
        groups[0].members,
        [1, 2, 3],
        "Ada, Ben and the user; never the teacher"
    );
    assert!(log.borrow()[0].contains("A group of students will hand in one shared answer"));
}
