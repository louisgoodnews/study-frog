#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The "My progress" tab: the grounded prompt, the missing-model fallback and the rendered report.
use studyfrog_ui::effect::EffectAssistant;

mod common;

use common::views::{assert_all_named, harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_agent::provider::{Protocol, Provider};
use studyfrog_service::agent::Connections;
use studyfrog_ui::agent_types::{AgentMsg, AgentTab, ChatPurpose};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::Screen;

const PROMPT: &str = "## Study data\n\nReviews: 12 in total, 2 today.";

fn progress_model(with_model: bool) -> Model {
    let mut m = open_model();
    m.state.screen = Screen::Agent;
    if with_model {
        let provider = Provider {
            name: "LocalLLM".into(),
            protocol: Protocol::Ollama,
            base_url: "http://127.0.0.1:11434".into(),
            model: "llama3".into(),
            allowed: true,
        };
        let c = Connections {
            providers: vec![provider],
            ..Connections::default()
        };
        apply(&mut m, Msg::Agent(AgentMsg::Loaded(c)));
        apply(&mut m, Msg::Agent(AgentMsg::Select("LocalLLM".into())));
    }
    apply(&mut m, Msg::Agent(AgentMsg::Tab(AgentTab::Progress)));
    m
}

#[test]
fn without_a_model_the_prompt_is_offered_to_copy_and_nothing_is_asked() {
    let mut h = harness(progress_model(false));
    h.run_steps(3);
    assert!(h.query_by_label("Explain my progress").is_some());

    let fx = apply(&mut h.state_mut().0, Msg::Agent(AgentMsg::ProgressRequest));
    assert!(
        fx.iter()
            .any(|e| matches!(e, Effect::Assistant(EffectAssistant::BuildProgress))),
        "the request builds the prompt from the vault"
    );
    h.run_steps(2);

    let fx = apply(
        &mut h.state_mut().0,
        Msg::Agent(AgentMsg::ProgressBuilt(Ok(PROMPT.into()))),
    );
    assert!(
        !fx.iter()
            .any(|e| matches!(e, Effect::Assistant(EffectAssistant::AgentChat { .. }))),
        "no model is asked when none is connected"
    );
    h.run_steps(3);
    let p = &h.state().0.state.agent.progress;
    assert_eq!(p.prompt.as_deref(), Some(PROMPT));
    assert!(
        p.notice
            .as_deref()
            .is_some_and(|n| n.contains("No model is connected"))
    );
    assert!(h.query_by_label("Copy the prompt").is_some());
    assert_all_named(&h, "progress tab without a model");
}

#[test]
fn with_a_model_the_prompt_is_sent_and_the_report_renders_with_headings() {
    let mut h = harness(progress_model(true));
    h.run_steps(2);

    let fx = apply(
        &mut h.state_mut().0,
        Msg::Agent(AgentMsg::ProgressBuilt(Ok(PROMPT.into()))),
    );
    let asked = fx.iter().any(|e| {
        matches!(
            e,
            Effect::Assistant(EffectAssistant::AgentChat { purpose: ChatPurpose::Progress, messages, .. })
                if messages.last().map(|m| m.content.as_str()) == Some(PROMPT)
        )
    });
    assert!(asked, "the grounded prompt goes to the connected model");

    let report = "## How you are doing\n\n- You remembered most items.\n\n## Next steps\n\n- Review the stubborn items first.";
    apply(
        &mut h.state_mut().0,
        Msg::Agent(AgentMsg::ProgressReplied(Ok(report.into()))),
    );
    h.run_steps(4);

    assert!(h.query_by_label_contains("How you are doing").is_some());
    assert!(
        h.query_by_label_contains("Review the stubborn items first")
            .is_some()
    );
    assert!(h.query_by_label("Copy the report").is_some());
    assert!(!h.state().0.state.agent.progress.busy);
    assert_all_named(&h, "progress tab with a report");
}
