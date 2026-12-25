//! Changing the connections of the profile in use: saving, removing and allowing them.
use std::path::Path;

use studyfrog_agent::provider::Provider;
use studyfrog_service::agent::{load_connections, save_providers, set_key};

use super::{agent, dir};
use crate::agent_types::AgentMsg;
use crate::exec::Worker;
use crate::msg::Msg;

/// Read the connections of the profile in use.
pub fn load(w: &Worker) -> Msg {
    agent(AgentMsg::Loaded(
        dir(w).map_or_else(Default::default, |d| load_connections(&d)),
    ))
}

/// Load the connections, apply `f` to the config folder and their list, then report the saved list.
fn change_connections(
    w: &Worker,
    f: impl FnOnce(&Path, Vec<Provider>) -> Result<(), String>,
) -> Msg {
    let Some(d) = dir(w) else {
        return agent(AgentMsg::Saved(Err(crate::view::help::tr(
            "ui-exec-no-config-dir",
        ))));
    };
    let current = load_connections(&d);
    let result = f(&d, current.providers).map(|()| load_connections(&d));
    agent(AgentMsg::Saved(result))
}

/// Save a connection and its key.
pub fn save(w: &Worker, provider: Provider, key: Option<String>) -> Msg {
    change_connections(w, |d, mut list| {
        list.push(provider.clone());
        save_providers(d, &list).map_err(|e| e.to_string())?;
        set_key(d, &provider.name, key.as_deref()).map_err(|e| e.to_string())
    })
}

/// Remove a connection and its key.
pub fn remove(w: &Worker, name: &str) -> Msg {
    change_connections(w, |d, list| {
        let rest: Vec<Provider> = list.into_iter().filter(|p| p.name != name).collect();
        save_providers(d, &rest).map_err(|e| e.to_string())?;
        set_key(d, name, None).map_err(|e| e.to_string())
    })
}

/// Allow or forbid sending text to a connection.
pub fn allow(w: &Worker, name: &str, on: bool) -> Msg {
    change_connections(w, |d, list| {
        let changed: Vec<Provider> = list
            .into_iter()
            .map(|p| {
                if p.name == name {
                    Provider { allowed: on, ..p }
                } else {
                    p
                }
            })
            .collect();
        save_providers(d, &changed).map_err(|e| e.to_string())
    })
}
