//! Builds the headless engine: the host's runtimes with no dialogs, the settings loaded, and the vault opened.

use crate::control_cmd::ControlPolicy;
use crate::control_engine::{Clock, Engine, run_phase, settle};
use crate::effect::{Effect, EffectVault};
use crate::exec::worker_with_host;
use crate::host::{Host, extensions_of};
use crate::model::Model;
use crate::msg::Msg;
use crate::msg::MsgVault;
use crate::runtime::paths;

/// A headless engine with the host's runtimes (no dialogs), its settings loaded and `vault` opened.
pub fn engine_new(
    host: Host,
    policy: ControlPolicy,
    clock: Clock,
    vault: Option<String>,
    events: Option<crate::control_events::EventBus>,
) -> Engine {
    let p = paths();
    let host = Host {
        folder_picker: None,
        file_picker: None,
        ..host
    };
    let mut model = Model::default();
    model.state.extensions = extensions_of(&host.registry);
    let mut worker = worker_with_host(
        p.as_ref().map(|p| p.config.clone()),
        p.as_ref().map(|p| p.models.clone()),
        host,
    );
    worker.state_dir = p.as_ref().map(|p| p.logs.clone());
    let logs = worker.state_dir.clone();
    let mut e = Engine {
        model,
        worker,
        policy,
        logs,
        clock,
        events,
    };
    settle(&mut e, vec![Effect::Vault(EffectVault::LoadAppSettings)]);
    e.model.state.app.tutorial_offered = true;
    let path = vault.or_else(|| e.model.state.app.vault.clone());
    if let Some(path) = path {
        run_phase(&mut e, vec![Msg::Vault(MsgVault::OpenRecent(path))]);
    }
    e
}
