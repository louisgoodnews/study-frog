use super::*;

pub(super) const GB: u64 = 1_000_000_000;

pub(super) fn model() -> Model {
    let mut m = open_model();
    m.state.screen = Screen::Agent;
    apply(&mut m, Msg::Agent(AgentMsg::Loaded(Connections::default())));
    m
}

/// A snapshot as a check would make it, for a computer with 16 GB and 8 GB free, no graphics card
/// that reports memory, and a service in the given state with the given models.
pub(super) fn snapshot(installed: Vec<Installed>, version: Option<&str>, binary: bool) -> Snapshot {
    let audit = Audit {
        os: Os::Linux,
        cpu: CpuInfo {
            model: Some("Test CPU".into()),
            logical_cores: Some(8),
            avx2: Some(true),
            ..CpuInfo::default()
        },
        ram_total: Some(16 * GB),
        ram_free: Some(8 * GB),
        ..Audit::default()
    };
    let status = status_of(
        "http://127.0.0.1:11434",
        version.map(str::to_owned),
        version.map(|_| Ok(installed.clone())),
        binary,
    );
    let catalog = builtin_catalog().expect("catalog");
    let suggestions = rank(&catalog, &audit, &status.installed);
    let guide = steps(audit.os, &status, "qwen2.5:1.5b");
    Snapshot {
        audit,
        status,
        suggestions,
        guide,
        catalog_error: None,
    }
}

pub(super) fn load(m: &mut Model, snap: Snapshot) {
    apply(
        m,
        Msg::Agent(AgentMsg::Ollama(OllamaMsg::Loaded(Box::new(snap)))),
    );
}

#[test]
pub(super) fn a_missing_ollama_is_said_and_the_setup_starts_at_install() {
    let mut m = model();
    load(&mut m, snapshot(Vec::new(), None, false));
    assert_eq!(
        m.state.agent.ollama.snapshot.as_ref().unwrap().status.state,
        OllamaState::Missing
    );
    let mut h = harness(m);
    h.run_steps(4);
    assert!(
        h.query_by_label_contains("Ollama is not installed")
            .is_some()
    );
    assert!(h.query_by_label_contains("1. Install Ollama").is_some());
    assert!(
        h.query_by_label_contains("Graphics card: none could be read")
            .is_some()
    );
    assert!(
        h.query_by_label_contains("Disk for models: unknown")
            .is_some()
    );
    assert_all_named(&h, "the setup panel with Ollama missing");
}

#[test]
pub(super) fn checking_asks_the_worker_for_a_fresh_audit_and_status() {
    let mut h = harness(model());
    h.run_steps(4);
    h.get_by_label("Check this computer").click();
    h.run_steps(2);
    let asked = h
        .state()
        .1
        .iter()
        .any(|e| matches!(e, Effect::Agent(AgentEffect::RefreshOllama)));
    assert!(asked, "the check goes to the worker: {:?}", h.state().1);
}

#[test]
pub(super) fn a_running_service_with_models_lists_them_and_offers_the_test_button() {
    let installed = vec![Installed {
        name: "qwen2.5:1.5b".into(),
        size_bytes: Some(986_000_000),
        parameter_size: None,
        quantization: None,
    }];
    let mut m = model();
    load(&mut m, snapshot(installed, Some("0.5.4"), true));
    let mut h = harness(m);
    // Tall enough that the suggestions are on screen to be clicked.
    h.set_size(eframe::egui::vec2(1000.0, 6000.0));
    h.run_steps(4);
    assert!(
        h.query_by_label_contains("Ollama 0.5.4 is ready with 1 model(s)")
            .is_some()
    );
    assert!(h.query_by_label_contains("Installed in Ollama").is_some());
    h.get_by_label("Test and use llama3.2:1b").click();
    h.run_steps(2);
    let asked =
        h.state().1.iter().any(
            |e| matches!(e, Effect::Agent(AgentEffect::TestLocalModel(n)) if n == "llama3.2:1b"),
        );
    assert!(asked, "the test goes to the worker: {:?}", h.state().1);
    assert_all_named(&h, "the setup panel with models");
}
