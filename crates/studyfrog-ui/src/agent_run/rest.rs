use super::*;

/// Starts an agent exam on the chosen number of questions, or reports that none are chosen.
pub(crate) fn start_exam(state: &mut State) -> Vec<Effect> {
    let count = state
        .agent
        .exam_count
        .trim()
        .parse::<usize>()
        .ok()
        .filter(|n| (1..=50).contains(n));
    let Some(count) = count else {
        return fail_in_place(
            state,
            "The number of questions is between 1 and 50.".to_owned(),
        );
    };
    match need_provider(&state.agent) {
        Err(e) => fail_in_place(state, e),
        Ok(_) => {
            let folders = state.agent.folders.clone();
            with_in_place(state, |a| AgentState {
                busy: true,
                error: None,
                exam: ExamState::default(),
                ..a
            });
            vec![Effect::Assistant(EffectAssistant::PrepareExam {
                folders,
                count,
            })]
        }
    }
}

/// Sends the chat messages to the selected provider and returns the effects.
pub(crate) fn chat(state: &mut State, messages: Vec<Message>) -> Vec<Effect> {
    let Some(p) = selected_provider(&state.agent) else {
        return Vec::new();
    };
    let system = exam_system(&state.agent.exam.items);
    let system = crate::mcp_tool_calls::with_tools(state, system);
    with_in_place(state, |a| AgentState {
        busy: true,
        exam: ExamState {
            chat: messages.clone(),
            ..a.exam
        },
        ..a
    });
    vec![Effect::Assistant(EffectAssistant::AgentChat {
        provider: p,
        system,
        messages,
        purpose: ChatPurpose::Exam,
    })]
}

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
