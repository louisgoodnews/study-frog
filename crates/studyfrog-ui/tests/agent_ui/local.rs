use super::*;

pub(super) fn local() -> Provider {
    Provider {
        name: "Local".into(),
        protocol: Protocol::Ollama,
        base_url: "http://localhost:11434".into(),
        model: "llama".into(),
        allowed: false,
    }
}

pub(super) fn cloud(allowed: bool) -> Provider {
    Provider {
        name: "Cloud".into(),
        protocol: Protocol::OpenAiCompatible,
        base_url: "https://api.example.com".into(),
        model: "m".into(),
        allowed,
    }
}

pub(super) fn model(providers: Vec<Provider>) -> Model {
    let mut m = open_model();
    m.state.screen = Screen::Agent;
    let c = Connections {
        providers,
        ..Connections::default()
    };
    apply(&mut m, Msg::Agent(AgentMsg::Loaded(c)));
    m
}

pub(super) fn agent(m: &mut Model, msg: AgentMsg) -> Vec<Effect> {
    apply(m, Msg::Agent(msg))
}

#[test]
pub(super) fn the_screen_lists_connections_with_consent_and_key_state() {
    let mut m = model(vec![local(), cloud(false)]);
    m.state.agent.connections.with_key.insert("Cloud".into());
    let mut h = harness(m);
    h.run_steps(2);
    for text in [
        "Assistant",
        "Use Local",
        "Use Cloud",
        "runs on this computer",
        "API key saved",
        "Allow sending text from my vault to api.example.com",
        "Remove Cloud",
        "New connection",
        "Add connection",
        "API key (not needed for a local model)",
    ] {
        assert!(h.query_all_by_label(text).count() >= 1, "missing {text}");
    }
    h.get_by_label("Allow sending text from my vault to api.example.com")
        .click();
    h.run_steps(2);
    assert!(
        h.state()
            .1
            .contains(&Effect::Agent(AgentEffect::AllowConnection(
                "Cloud".into(),
                true
            )))
    );
    assert_all_named(&h, "assistant connections");
}

#[test]
pub(super) fn adding_a_connection_is_checked_and_a_protocol_fills_in_its_usual_address() {
    let mut m = model(vec![]);
    agent(
        &mut m,
        AgentMsg::Form(FormEdit::Protocol(Protocol::Anthropic)),
    );
    assert_eq!(m.state.agent.form.base_url, "https://api.anthropic.com");
    assert!(agent(&mut m, AgentMsg::AddConnection).is_empty());
    assert!(m.state.agent.error.is_some(), "no name or model yet");
    agent(&mut m, AgentMsg::Form(FormEdit::Name("Claude".into())));
    agent(&mut m, AgentMsg::Form(FormEdit::Model("claude".into())));
    assert!(agent(&mut m, AgentMsg::AddConnection).is_empty());
    assert!(m.state.agent.error.as_ref().unwrap().contains("API key"));
    agent(&mut m, AgentMsg::Form(FormEdit::Key(" sk-1 ".into())));
    let fx = agent(&mut m, AgentMsg::AddConnection);
    let [Effect::Assistant(EffectAssistant::SaveConnection { provider, key })] = &fx[..] else {
        panic!("{fx:?}")
    };
    assert_eq!(
        (provider.name.as_str(), provider.allowed, key.as_deref()),
        ("Claude", false, Some("sk-1"))
    );
}
