//! The connections part of the assistant screen: reading, the form and adding one. Pure.
use crate::effect::EffectAssistant;

use studyfrog_agent::provider::{Provider, default_base_url, default_models, is_local};
use studyfrog_agent::settings::provider_problem;
use studyfrog_agent::wiki::Change;
use studyfrog_service::agent::Connections;

use crate::agent_types::{AgentState, ConnForm, FormEdit};
use crate::agent_ui::{fail_in_place, with_in_place};
use crate::effect::Effect;
use crate::model::ui_language::label;
use crate::state::State;

/// Replaces the connection list after a load; keeps the selected connection if it still exists, otherwise picks the first one.
pub(crate) fn loaded(state: &mut State, c: Connections) {
    with_in_place(state, |a| {
        let keep = a
            .selected
            .clone()
            .filter(|n| c.providers.iter().any(|p| &p.name == n));
        let selected = keep.or_else(|| c.providers.first().map(|p| p.name.clone()));
        AgentState {
            selected,
            connections: c,
            ..a
        }
    });
}

/// The model for the form after the protocol changed: the new protocol's first suggestion when the
/// model is empty or was only the old protocol's suggestion, else what the user typed.
fn suggested_model(f: &ConnForm, protocol: studyfrog_agent::provider::Protocol) -> String {
    let untouched = f.model.is_empty() || default_models(f.protocol).contains(&f.model.as_str());
    match default_models(protocol).first() {
        Some(first) if untouched => (*first).to_owned(),
        None if untouched => String::new(),
        _ => f.model.clone(),
    }
}

/// Applies one field edit to the connection form; changing the protocol resets the base URL and model to that protocol's defaults.
pub(crate) fn form_edit(a: AgentState, e: FormEdit) -> AgentState {
    let f = a.form.clone();
    let form = match e {
        FormEdit::Name(name) => ConnForm { name, ..f },
        FormEdit::Protocol(protocol) => ConnForm {
            protocol,
            base_url: default_base_url(protocol).to_owned(),
            model: suggested_model(&f, protocol),
            ..f
        },
        FormEdit::BaseUrl(base_url) => ConnForm { base_url, ..f },
        FormEdit::Model(model) => ConnForm { model, ..f },
        FormEdit::Key(key) => ConnForm { key, ..f },
    };
    AgentState { form, ..a }
}

/// Checks the connection form and, when valid, returns the effect that saves it with its key; a remote connection without a key is refused.
pub(crate) fn add_connection(state: &mut State) -> Vec<Effect> {
    let f = state.agent.form.clone();
    let p = Provider {
        name: f.name.trim().to_owned(),
        protocol: f.protocol,
        base_url: f.base_url.trim().trim_end_matches('/').to_owned(),
        model: f.model.trim().to_owned(),
        allowed: false,
    };
    if let Some(why) = provider_problem(&p, &state.agent.connections.providers) {
        return fail_in_place(state, why);
    }
    if !is_local(&p)
        && f.key.trim().is_empty()
        && p.protocol != studyfrog_agent::provider::Protocol::Ollama
    {
        let msg = label(&state.lang, "ui-agent-conn-need-key").into_owned();
        return fail_in_place(state, msg);
    }
    let key = Some(f.key.trim().to_owned()).filter(|k| !k.is_empty());
    with_in_place(state, |a| AgentState { error: None, ..a });
    vec![Effect::Assistant(EffectAssistant::SaveConnection {
        provider: p,
        key,
    })]
}

/// The accepted changes of a proposal.
pub fn accepted_changes(r: &crate::agent_types::Reviewing) -> Vec<Change> {
    r.proposal
        .changes
        .iter()
        .zip(&r.accepted)
        .filter(|(_, on)| **on)
        .map(|(c, _)| c.clone())
        .collect()
}

/// The provider in use, if one is chosen and still exists.
pub fn selected_provider(a: &crate::agent_types::AgentState) -> Option<Provider> {
    let name = a.selected.as_ref()?;
    a.connections
        .providers
        .iter()
        .find(|p| &p.name == name)
        .cloned()
}
