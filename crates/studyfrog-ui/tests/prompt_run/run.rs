use super::*;

pub(super) fn run(m: &mut Model, msg: PromptRunMsg) -> Vec<Effect> {
    apply(m, Msg::Prompts(PromptsMsg::Run(msg)))
}

pub(super) fn connect(m: &mut Model, base: &str, allowed: bool) {
    let p = Provider {
        name: "Chat".into(),
        protocol: Protocol::Ollama,
        base_url: base.into(),
        model: "m".into(),
        allowed,
    };
    apply(
        m,
        Msg::Agent(AgentMsg::Loaded(Connections {
            providers: vec![p],
            ..Connections::default()
        })),
    );
    apply(m, Msg::Agent(AgentMsg::Select("Chat".into())));
}

pub(super) fn file(label: &str, text: &str) -> String {
    let d = std::env::temp_dir().join(format!("sf-prompt-run-{label}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("notes.txt");
    std::fs::write(&p, text).unwrap();
    p.display().to_string()
}

#[test]
pub(super) fn the_prompt_and_the_file_are_shown_and_only_a_press_of_send_sends_them() {
    let (_v, mut m, mut w) = opened("prompt-run");
    m.state.screen = Screen::Agent;
    connect(&mut m, "http://localhost:11434", false);
    run(&mut m, PromptRunMsg::Choose("flashcards"));
    run(
        &mut m,
        PromptRunMsg::Path(file("a", "The mitochondrion makes ATP.")),
    );
    let fx = run(&mut m, PromptRunMsg::Prepare);
    common::run_to_idle(&mut m, &mut w, fx);
    let out = m.state.prompt_run.outgoing.clone().expect("shown first");
    assert_eq!(out.len(), 1);
    assert!(out[0].content.contains("Create flashcards") || out[0].content.contains("flashcards"));
    assert!(out[0].content.contains("`notes.txt`") && out[0].content.contains("mitochondrion"));
    assert!(m.state.prompt_run.convo.is_empty(), "nothing went out yet");

    let fx = run(&mut m, PromptRunMsg::Send);
    let [
        Effect::Assistant(EffectAssistant::AgentChat {
            messages, purpose, ..
        }),
    ] = fx.as_slice()
    else {
        panic!("{fx:?}")
    };
    assert_eq!((messages, purpose), (&out, &ChatPurpose::Prompt));
    assert!(m.state.prompt_run.outgoing.is_none() && m.state.prompt_run.busy);
}

#[test]
pub(super) fn a_remote_connection_that_was_not_allowed_gets_nothing() {
    let (_v, mut m, mut w) = opened("prompt-run-remote");
    connect(&mut m, "https://api.example.com/v1", false);
    run(&mut m, PromptRunMsg::Choose("notes"));
    run(&mut m, PromptRunMsg::Path(file("b", "text")));
    let fx = run(&mut m, PromptRunMsg::Prepare);
    common::run_to_idle(&mut m, &mut w, fx);
    assert!(run(&mut m, PromptRunMsg::Send).is_empty());
    assert!(
        m.state
            .prompt_run
            .error
            .as_deref()
            .unwrap()
            .contains("Allow sending")
    );
    assert!(
        m.state.prompt_run.outgoing.is_some(),
        "still waiting, nothing sent"
    );
}

#[test]
pub(super) fn the_file_is_checked_before_anything_is_shown() {
    let (_v, mut m, mut w) = opened("prompt-run-bad");
    connect(&mut m, "http://localhost:11434", false);
    let fx = run(&mut m, PromptRunMsg::Prepare);
    assert!(
        fx.is_empty() && m.state.prompt_run.error.is_some(),
        "needs a prompt and a file"
    );
    run(&mut m, PromptRunMsg::Choose("notes"));
    run(&mut m, PromptRunMsg::Path("/nonexistent/x.txt".into()));
    let fx = run(&mut m, PromptRunMsg::Prepare);
    common::run_to_idle(&mut m, &mut w, fx);
    assert!(m.state.prompt_run.outgoing.is_none() && !m.state.prompt_run.busy);
    assert!(
        m.state
            .prompt_run
            .error
            .as_deref()
            .unwrap()
            .contains("x.txt")
    );
}
