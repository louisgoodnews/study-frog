//! The answers of the achievements, graph, assistant, settings and match screens. Pure.

use serde_json::{Value, json};

use crate::achievements::visible;
use crate::agent_types::selected_provider;
use crate::app_settings_ui::{SHOWN, current_tab, tab_key, tab_label};
use crate::state::State;

/// The achievements answer: whether the list is loaded, its visible entries and the filter.
pub(super) fn achievements_json(state: &State) -> Value {
    let entries = state.achievements.as_ref().map(|r| r.entries.as_slice());
    let shown: Vec<Value> = entries
        .map(|all| visible(all, &state.achievements_filter))
        .unwrap_or_default()
        .iter()
        .map(|e| {
            json!({
                "rule": e.rule, "title": e.title, "description": e.description,
                "stack": e.stack, "key": e.key, "metric": format!("{:?}", e.metric).to_lowercase(),
                "value": e.value, "threshold": e.threshold, "unlocked": e.unlocked.is_some(),
            })
        })
        .collect();
    json!({
        "loaded": entries.is_some(), "count": shown.len(),
        "filter": format!("{:?}", state.achievements_filter).to_lowercase(), "entries": shown,
    })
}

/// The graph answer: the node and edge counts, or an error when no vault is open.
pub(super) fn graph_json(state: &State) -> Result<Value, String> {
    let g = state
        .graph
        .as_ref()
        .ok_or("the graph is not loaded (open a vault first)")?;
    Ok(json!({"nodes": g.graph.nodes.len(), "edges": g.graph.edges.len()}))
}

/// The assistant answer: the providers, the selection, the chat state and the last reply.
pub(super) fn assistant_json(state: &State) -> Value {
    let a = &state.agent;
    let providers: Vec<Value> = a
        .connections
        .providers
        .iter()
        .map(|p| {
            json!({
                "name": p.name, "protocol": format!("{:?}", p.protocol), "model": p.model,
                "allowed": p.allowed, "with_key": a.connections.with_key.contains(&p.name),
            })
        })
        .collect();
    let last_reply = a
        .chat_messages
        .iter()
        .rev()
        .find(|m| matches!(m.role, studyfrog_agent::provider::Role::Assistant))
        .map(|m| m.content.clone());
    json!({
        "tab": format!("{:?}", a.tab).to_lowercase(),
        "configured": selected_provider(a).is_some(),
        "selected": a.selected, "providers": providers,
        "chat_messages": a.chat_messages.len(), "busy": a.chat_busy,
        "last_reply": last_reply, "error": a.error,
    })
}

/// The settings answer: the open section, the listed sections and the slow-answer notice flag.
pub(super) fn settings_json(state: &State) -> Value {
    let sections: Vec<Value> = SHOWN
        .iter()
        .map(|t| json!({"key": tab_key(*t), "label": tab_label(*t)}))
        .collect();
    json!({
        "tab": tab_key(current_tab(&state.app)),
        "sections": sections,
        "slow_answer_notice": !state.app.slow_answer_notice_off,
    })
}

/// The match answer: whether a match runs and, if so, its tiles, progress and scores.
pub(super) fn match_json(state: &State) -> Value {
    let Some(m) = &state.match_state else {
        return json!({"active": false});
    };
    let s = &m.session;
    json!({
        "active": true, "stack": m.stack_path, "tiles": s.tiles.len(),
        "pairs_remaining": s.pairs_remaining, "completed": s.completed,
        "mismatches": s.mismatches, "best_streak": s.best_streak,
        "elapsed_ms": s.elapsed_ms, "high_score": m.high_score,
    })
}
