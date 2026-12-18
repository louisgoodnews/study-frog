use super::*;

pub(super) static SEEN: Mutex<Vec<HttpRequest>> = Mutex::new(Vec::new());

pub(super) fn fake(req: &HttpRequest) -> Result<HttpResponse, String> {
    SEEN.lock().unwrap().push(req.clone());
    Ok(HttpResponse {
        headers: Vec::new(),
        status: 200,
        body: r#"{"choices":[{"message":{"content":"pong"}}]}"#.into(),
    })
}

pub(super) fn scratch(label: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("studyfrog-agent-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

pub(super) fn remote(allowed: bool) -> Provider {
    Provider {
        name: "Cloud".into(),
        protocol: Protocol::OpenAiCompatible,
        base_url: "https://api.example.com".into(),
        model: "m".into(),
        allowed,
    }
}

pub(super) fn hi() -> Vec<Message> {
    vec![Message {
        role: Role::User,
        content: "ping".into(),
    }]
}

#[cfg(unix)]
#[test]
pub(super) fn connections_and_keys_are_stored_privately_and_a_remote_model_waits_for_permission() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch("conn");
    save_providers(&dir, &[remote(false)]).unwrap();
    set_key(&dir, "Cloud", Some(" sk-secret ")).unwrap();
    let c = load_connections(&dir);
    assert_eq!(
        (c.providers.len(), c.with_key.contains("Cloud"), c.error),
        (1, true, None)
    );
    let meta = fs::metadata(dir.join("secrets.toml")).unwrap();
    assert_eq!(meta.permissions().mode() & 0o777, 0o600);
    assert!(
        !fs::read_to_string(dir.join("providers.toml"))
            .unwrap()
            .contains("sk-secret"),
        "keys are not in providers.toml"
    );
    assert!(
        save_providers(&dir, &[remote(false), remote(true)]).is_err(),
        "names are unique"
    );

    let ctx = Ask {
        config_dir: &dir,
        log_dir: Some(&dir),
        now_ms: 1_800_000_000_000,
    };
    let before = SEEN.lock().unwrap().len();
    let refused = ask(fake, &remote(false), ctx, "sys", &hi()).unwrap_err();
    assert!(refused.contains("may not be sent"), "{refused}");
    assert_eq!(SEEN.lock().unwrap().len(), before, "nothing was sent");
    assert_eq!(ask(fake, &remote(true), ctx, "sys", &hi()).unwrap(), "pong");
    let sent = SEEN.lock().unwrap().last().cloned().unwrap();
    assert!(
        sent.headers
            .contains(&("Authorization".into(), "Bearer sk-secret".into()))
    );
    let log = fs::read_to_string(dir.join("agent.log")).unwrap();
    assert!(
        log.contains("Cloud api.example.com 200")
            && !log.contains("ping")
            && !log.contains("sk-secret"),
        "{log}"
    );

    set_key(&dir, "Cloud", None).unwrap();
    assert!(
        ask(fake, &remote(true), ctx, "sys", &hi())
            .unwrap_err()
            .contains("needs an API key")
    );
    fs::write(dir.join("secrets.toml"), "oops = 1").unwrap();
    assert!(
        load_connections(&dir)
            .error
            .unwrap()
            .contains("secrets.toml is not used")
    );
    let _ = fs::remove_dir_all(&dir);
}

pub(super) fn write(dir: &std::path::Path, rel: &str, n: u128, kind: &str, body: &str) {
    let text = format!(
        "---\nid: {}\nkind: {kind}\ntitle: T{n}\n---\n{body}",
        format_ulid(Uid(n))
    );
    let path = dir.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

pub(super) fn vault(label: &str) -> (PathBuf, studyfrog_service::session::VaultSession) {
    let dir = scratch(label);
    write(&dir, "a/_stack.md", 1, "stack", "");
    write(&dir, "a/n.md", 2, "note", "About [[T3]].\n");
    write(&dir, "a/c.md", 3, "card", "front?\n???\nback\n");
    write(&dir, "a/q.md", 4, "question", "Prompt?\n???\nReference\n");
    write(&dir, "z/_stack.md", 5, "stack", "");
    write(&dir, "z/n.md", 6, "note", "other");
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();
    (dir, s)
}

#[test]
pub(super) fn the_context_holds_only_the_chosen_stacks_and_respects_the_budget() {
    let (dir, s) = vault("ctx");
    let c = wiki_context(&s, &["a".to_owned()]).unwrap();
    assert_eq!(c.stacks, [("a".to_owned(), "T1".to_owned())]);
    assert_eq!(c.items.len(), 3, "the other stack is not included");
    assert!(c.items.iter().any(|i| i.kind == "card"
        && i.text.contains("Front: front?")
        && i.text.contains("Back: back")));
    assert_eq!(c.left_out, 0);
    let _ = fs::remove_dir_all(&dir);
}
