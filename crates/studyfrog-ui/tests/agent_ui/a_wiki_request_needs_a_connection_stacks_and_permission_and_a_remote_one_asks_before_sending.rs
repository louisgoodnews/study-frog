use super::*;

#[test]
pub(super) fn a_wiki_request_needs_a_connection_stacks_and_permission_and_a_remote_one_asks_before_sending()
 {
    let mut m = model(vec![cloud(false)]);
    assert!(agent(&mut m, AgentMsg::PrepareWiki).is_empty());
    assert!(
        m.state
            .agent
            .error
            .as_ref()
            .unwrap()
            .contains("Tick the stacks")
    );
    agent(&mut m, AgentMsg::Folder("french".into(), true));
    assert!(agent(&mut m, AgentMsg::PrepareWiki).is_empty());
    assert!(
        m.state
            .agent
            .error
            .as_ref()
            .unwrap()
            .contains("Allow sending")
    );
    m.state.agent.connections.providers = vec![cloud(true)];
    let fx = agent(&mut m, AgentMsg::PrepareWiki);
    assert_eq!(
        fx,
        [Effect::Assistant(EffectAssistant::PrepareWiki {
            folders: vec!["french".into()],
            pdf: None
        })]
    );
    let ctx = studyfrog_service::agent_vault::WikiContext {
        stacks: vec![("french".into(), "French".into())],
        chars: 40,
        ..Default::default()
    };
    assert!(
        agent(&mut m, AgentMsg::WikiPrepared(Ok(Box::new(ctx)))).is_empty(),
        "a remote model waits for the go-ahead"
    );
    assert!(m.state.agent.pending.is_some());
    let fx = agent(&mut m, AgentMsg::SendWiki);
    assert!(matches!(
        &fx[..],
        [Effect::Assistant(EffectAssistant::AgentChat { .. })]
    ));
    assert!(m.state.agent.busy && m.state.agent.pending.is_none());
}

#[test]
pub(super) fn a_local_model_is_asked_without_a_second_click_and_proposals_are_reviewed_then_applied()
 {
    let mut m = model(vec![local()]);
    agent(&mut m, AgentMsg::Folder("french".into(), true));
    let ctx = studyfrog_service::agent_vault::WikiContext {
        stacks: vec![("french".into(), "French".into())],
        ..Default::default()
    };
    let fx = agent(&mut m, AgentMsg::WikiPrepared(Ok(Box::new(ctx))));
    assert!(
        matches!(
            &fx[..],
            [Effect::Assistant(EffectAssistant::AgentChat { .. })]
        ),
        "{fx:?}"
    );
    let proposal = studyfrog_agent::wiki::Proposal {
        summary: "Index".into(),
        changes: vec![
            studyfrog_agent::wiki::Change::CreateNote {
                stack: "french".into(),
                title: "Index".into(),
                body: "- x".into(),
            },
            studyfrog_agent::wiki::Change::CreateCard {
                stack: "french".into(),
                front: "f".into(),
                back: "b".into(),
                source: None,
            },
        ],
        rejected: vec!["Change 3: nope".into()],
    };
    agent(&mut m, AgentMsg::WikiReplied(Ok(Box::new(proposal))));
    let mut h = harness(m);
    h.run_steps(2);
    h.get_by_label("Work the vault").click();
    h.run_steps(2);
    for text in [
        "Proposal",
        "Index",
        "Change 3: nope",
        "Accept change 1: New note \"Index\" in french",
        "Apply accepted changes",
        "Discard proposal",
    ] {
        assert!(h.query_all_by_label(text).count() >= 1, "missing {text}");
    }
    h.get_by_label("Accept change 2: New card in french: f")
        .click();
    h.run_steps(2);
    h.get_by_label("Apply accepted changes").click();
    h.run_steps(2);
    let fx = h.state().1.clone();
    let applied = fx.iter().find_map(|e| match e {
        Effect::Assistant(EffectAssistant::ApplyChanges(c)) => Some(c.len()),
        _ => None,
    });
    assert_eq!(
        applied,
        Some(1),
        "only the accepted change goes ahead: {fx:?}"
    );
    assert_all_named(&h, "assistant proposal");
}
