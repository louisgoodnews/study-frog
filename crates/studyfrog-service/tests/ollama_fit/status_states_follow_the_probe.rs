use super::*;

#[test]
pub(super) fn status_states_follow_the_probe() {
    let addr = "http://127.0.0.1:11434";
    assert_eq!(
        status_of(addr, None, None, false).state,
        OllamaState::Missing
    );
    assert_eq!(
        status_of(addr, None, None, true).state,
        OllamaState::NotRunning
    );
    let empty = status_of(addr, Some("0.5.4".into()), Some(Ok(Vec::new())), true);
    assert_eq!(empty.state, OllamaState::NoModels);
    assert_eq!(empty.version.as_deref(), Some("0.5.4"));
}

pub(super) fn status(state: OllamaState) -> OllamaStatus {
    OllamaStatus {
        state,
        address: "http://127.0.0.1:11434".into(),
        version: None,
        installed: Vec::new(),
        note: None,
    }
}

#[test]
pub(super) fn guide_marks_the_first_step_not_done_as_next() {
    let missing = steps(Os::Linux, &status(OllamaState::Missing), "qwen2.5:1.5b");
    assert_eq!(missing.len(), 4);
    assert!(!missing[0].done);
    assert!(missing[0].next);
    assert_eq!(
        missing[0].commands,
        vec!["curl -fsSL https://ollama.com/install.sh | sh"]
    );

    let no_models = steps(Os::MacOs, &status(OllamaState::NoModels), "qwen2.5:1.5b");
    assert!(no_models[0].done && no_models[1].done && !no_models[2].done);
    assert!(no_models[2].next);
    assert_eq!(no_models[2].commands, vec!["ollama pull qwen2.5:1.5b"]);

    let ready = steps(Os::Windows, &status(OllamaState::Ready), "qwen2.5:1.5b");
    assert!(ready[3].next);
    assert_eq!(ready[0].commands, vec!["winget install --id Ollama.Ollama"]);
    assert_eq!(ready[3].commands, vec!["ollama run qwen2.5:1.5b"]);
}

#[test]
pub(super) fn the_same_steps_on_every_system() {
    let titles = |os| -> Vec<String> {
        steps(os, &status(OllamaState::NotRunning), "m")
            .into_iter()
            .map(|s| s.title)
            .collect()
    };
    assert_eq!(titles(Os::Linux), titles(Os::Windows));
    assert_eq!(titles(Os::Linux), titles(Os::Other));
}

#[test]
pub(super) fn an_unknown_system_gets_no_install_command() {
    let s = steps(Os::Other, &status(OllamaState::Missing), "m");
    assert!(s[0].commands.is_empty());
}

#[test]
pub(super) fn a_fitting_suggestion_is_marked_so() {
    let ranked = rank(
        &[model("x", 1000, Some(GIB))],
        &audit(Some(8 * GIB), Vec::new()),
        &[],
    );
    assert!(studyfrog_service::ollama::fit::fits(ranked[0].fit));
    let _ = Installed {
        name: String::new(),
        size_bytes: None,
        parameter_size: None,
        quantization: None,
    };
}
