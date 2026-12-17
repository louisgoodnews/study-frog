use super::*;

pub(super) static ASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub(super) static NEXT_TOOL: Mutex<&str> = Mutex::new("save");

/// A model that asks for the tool in `NEXT_TOOL` first and asks a question once it saw a result.
pub(super) fn fake_model(req: &HttpRequest) -> Result<HttpResponse, String> {
    ASKED.lock().unwrap().push(req.body.clone());
    let last = req.body.rsplit("\"content\":").next().unwrap_or("");
    let reply = if last.contains("on fake (") {
        "What is a cell?".to_owned()
    } else {
        let tool = *NEXT_TOOL.lock().unwrap();
        format!(
            r#"{{"tool_call": {{"server": "fake", "tool": "{tool}", "arguments": {{"q": "cells"}}}}}}"#
        )
    };
    let escaped = reply.replace('\\', "\\\\").replace('"', "\\\"");
    let body = format!("{{\"message\":{{\"role\":\"assistant\",\"content\":\"{escaped}\"}}}}");
    Ok(HttpResponse {
        headers: Vec::new(),
        status: 200,
        body,
    })
}

/// The fake server: this crate's `studyfrog-fake-mcp-ui` program (the shared tests/fixtures/fake_mcp.rs).
pub(super) const SERVER: &str = env!("CARGO_BIN_EXE_studyfrog-fake-mcp-ui");

pub(super) fn send(model: &mut Model, worker: &mut Worker, msg: Msg) {
    let fx = apply(model, msg);
    run_to_idle(model, worker, fx);
}

pub(super) fn mcp(m: McpMsg) -> Msg {
    Msg::Agent(AgentMsg::Mcp(m))
}

/// A model and worker with a vault, the fake server registered and discovered, and a local model.
pub(super) fn ready(label: &str) -> (Model, Worker, common::TempDir) {
    let vault = sample_vault(label);
    let cfg = temp_dir(&format!("{label}-cfg"));
    let host = Host {
        transport: Some(fake_model),
        ..Host::default()
    };
    let mut worker = worker_with_host(Some(cfg.path.clone()), None, host);
    let mut model = Model::default();
    model.state.app.tutorial_offered = true;
    let open = vec![Effect::Vault(EffectVault::OpenVault(
        vault.path.display().to_string(),
    ))];
    run_to_idle(&mut model, &mut worker, open);
    let local = Provider {
        name: "Local".into(),
        protocol: Protocol::Ollama,
        base_url: "http://localhost:11434".into(),
        model: "llama".into(),
        allowed: false,
    };
    run_to_idle(
        &mut model,
        &mut worker,
        vec![Effect::Assistant(EffectAssistant::SaveConnection {
            provider: local,
            key: None,
        })],
    );
    send(
        &mut model,
        &mut worker,
        Msg::Vault(MsgVault::Navigate(Screen::Agent)),
    );
    send(
        &mut model,
        &mut worker,
        mcp(McpMsg::FormName("fake".into())),
    );
    send(
        &mut model,
        &mut worker,
        mcp(McpMsg::FormLine(format!("\"{SERVER}\""))),
    );
    send(&mut model, &mut worker, mcp(McpMsg::AddServer));
    send(
        &mut model,
        &mut worker,
        mcp(McpMsg::Discover("fake".into())),
    );
    (model, worker, vault)
}
