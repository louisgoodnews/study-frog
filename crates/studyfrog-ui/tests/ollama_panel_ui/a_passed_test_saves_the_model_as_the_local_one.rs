use super::*;

#[test]
pub(super) fn a_passed_test_saves_the_model_as_the_local_one() {
    let mut m = model();
    load(&mut m, snapshot(Vec::new(), Some("0.5.4"), true));
    apply(
        &mut m,
        Msg::Agent(AgentMsg::Ollama(OllamaMsg::Choose("llama3.2:1b".into()))),
    );
    assert_eq!(m.state.agent.ollama.testing.as_deref(), Some("llama3.2:1b"));
    let effects = apply(
        &mut m,
        Msg::Agent(AgentMsg::Ollama(OllamaMsg::Tested(
            "llama3.2:1b".into(),
            Ok("OK".into()),
        ))),
    );
    assert!(
        effects.iter().any(
            |e| matches!(e, Effect::Agent(AgentEffect::SetLocalModel(n)) if n == "llama3.2:1b")
        )
    );
    let mut saved = Connections::default();
    saved.providers.push(studyfrog_agent::provider::Provider {
        name: LOCAL_NAME.into(),
        protocol: Protocol::Ollama,
        base_url: "http://127.0.0.1:11434".into(),
        model: "llama3.2:1b".into(),
        allowed: true,
    });
    apply(
        &mut m,
        Msg::Agent(AgentMsg::Ollama(OllamaMsg::LocalSet(Ok(saved)))),
    );
    assert_eq!(m.state.agent.selected.as_deref(), Some(LOCAL_NAME));
    let mut h = harness(m);
    h.run_steps(4);
    assert!(
        h.query_by_label_contains("Test passed for llama3.2:1b")
            .is_some()
    );
}

#[test]
pub(super) fn a_failed_test_saves_nothing() {
    let mut m = model();
    load(&mut m, snapshot(Vec::new(), Some("0.5.4"), true));
    apply(
        &mut m,
        Msg::Agent(AgentMsg::Ollama(OllamaMsg::Choose("llama3.2:1b".into()))),
    );
    let effects = apply(
        &mut m,
        Msg::Agent(AgentMsg::Ollama(OllamaMsg::Tested(
            "llama3.2:1b".into(),
            Err("model not found".into()),
        ))),
    );
    assert!(effects.is_empty(), "nothing is saved after a failed test");
    assert!(m.state.agent.ollama.testing.is_none());
    assert_ne!(m.state.agent.selected.as_deref(), Some(LOCAL_NAME));
}
