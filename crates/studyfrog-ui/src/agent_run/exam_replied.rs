use super::*;

/// Stores the exam reply, or the error the provider reported.
pub(crate) fn exam_replied(state: &mut State, result: Result<String, String>) -> Vec<Effect> {
    let text = match result {
        Ok(t) => t,
        Err(e) => return fail_in_place(state, e),
    };
    let uids: Vec<String> = state
        .agent
        .exam
        .items
        .iter()
        .map(|i| i.uid.clone())
        .collect();
    let results = parse_results(&text, &uids);
    let shown = Message {
        role: Role::Assistant,
        content: text.clone(),
    };
    with_in_place(state, |a| {
        let mut chat = a.exam.chat.clone();
        chat.push(Message {
            content: without_results(&shown.content),
            ..shown
        });
        AgentState {
            busy: false,
            error: None,
            exam: ExamState {
                chat,
                results: results.or(a.exam.results.clone()),
                ..a.exam
            },
            ..a
        }
    })
}
