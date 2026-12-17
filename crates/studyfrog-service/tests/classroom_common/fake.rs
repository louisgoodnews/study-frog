use super::*;

/// A fake model that logs every prompt (system then user) and answers by task: numbered teacher
/// replies, numbered student questions.
pub fn fake(
    log: &RefCell<Vec<String>>,
) -> impl FnMut(&[PromptMessage]) -> Result<String, String> + '_ {
    move |messages| {
        let n = log.borrow().len() + 1;
        let system = &messages[0].content;
        let user = &messages[1].content;
        log.borrow_mut().push(format!("{system}\n{user}"));
        Ok(if system.contains("Task: answer") {
            format!("Teacher answer {n}.")
        } else if system.contains("a student in a study classroom") {
            format!("Question {n}?")
        } else {
            format!("Teacher reply {n}.")
        })
    }
}

pub fn stored(s: &VaultSession, id: Uid) -> studyfrog_core::classroom::ClassroomSession {
    load_session(&s.conn, id).unwrap().unwrap()
}

pub fn task_json(mode: &str) -> String {
    format!(
        r#"{{"title": "Cell walls", "prompt": "Say what a cell wall does.", "mode": "{mode}", "rubric": ["Names the function"]}}"#
    )
}

/// A fake model that logs each prompt and numbers its replies: "Idea 1.", "Idea 2.", ...
pub fn numbered(
    log: &RefCell<Vec<String>>,
) -> impl FnMut(&[PromptMessage]) -> Result<String, String> + '_ {
    move |messages| {
        let n = log.borrow().len() + 1;
        log.borrow_mut()
            .push(format!("{}\n{}", messages[0].content, messages[1].content));
        Ok(format!("Idea {n}."))
    }
}

/// A session with one group task for Ada, Ben and the user (group 0) and a group-less solo task.
pub fn with_group_task(s: &VaultSession, id: Uid) -> Uid {
    let p = local();
    let lecture = Lecture {
        vault: s,
        provider: &p,
        id,
    };
    let reply = task_json("group");
    let mut model = |_: &[PromptMessage]| -> Result<String, String> { Ok(reply.clone()) };
    let ids = IdSource {
        now_ms: 1_000,
        random: [4; 10],
    };
    assign_task(&lecture, &mut model, ids, Assignees::Groups { size: 2 }).unwrap()
}
