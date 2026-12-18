use super::*;

/// One line per call in `agent.log`: when, which connection, which host, the answer's status and how
/// long it took. Never the text sent or received, and never a key.
pub fn log_call(log_dir: Option<&Path>, line: &str) {
    let Some(dir) = log_dir else { return };
    if fs::create_dir_all(dir).is_err() {
        return;
    }
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("agent.log"))
    {
        let _ = writeln!(f, "{line}");
    }
}

/// Everything one question needs besides the provider.
#[derive(Debug, Clone, Copy)]
pub struct Ask<'a> {
    /// The config folder (for the key).
    pub config_dir: &'a Path,
    /// Where to log the call, if anywhere.
    pub log_dir: Option<&'a Path>,
    /// The time, in Unix milliseconds, for the log.
    pub now_ms: i64,
}

/// Ask `provider` to continue `messages`. Refused before anything is sent when the provider is remote
/// and the user has not allowed it.
pub fn ask(
    transport: Transport,
    provider: &Provider,
    ctx: Ask<'_>,
    system: &str,
    messages: &[Message],
) -> Result<String, String> {
    if !may_send(provider) {
        return Err(format!(
            "Text from your vault may not be sent to {} until you allow it for that connection.",
            provider.name
        ));
    }
    let key = keys_of(ctx.config_dir)?.remove(&provider.name);
    let request = build_request(provider, key.as_deref(), system, messages)?;
    let host = host_of(&request.url).to_owned();
    let result = transport(&request).and_then(|r| parse_reply(provider, &r).map(|t| (r.status, t)));
    let status = result.as_ref().map_or_else(
        |e| format!("failed: {}", e.chars().take(80).collect::<String>()),
        |(s, _)| s.to_string(),
    );
    log_call(
        ctx.log_dir,
        &format!("{} {} {host} {status}", ctx.now_ms, provider.name),
    );
    result.map(|(_, text)| text)
}

/// Check that a connection answers: one tiny request with no vault text in it, through the same
/// path as every question (the same consent rule for remote providers, the same log line). The
/// answer is a sentence for the user; the API key never appears in it, even when a server echoes it.
pub fn test_connection(
    transport: Transport,
    provider: &Provider,
    ctx: Ask<'_>,
) -> Result<String, String> {
    let ping = [Message {
        role: studyfrog_agent::provider::Role::User,
        content: "Reply with the single word OK.".to_owned(),
    }];
    let key = keys_of(ctx.config_dir)
        .ok()
        .and_then(|mut k| k.remove(&provider.name))
        .filter(|k| !k.is_empty());
    let hide = |text: String| match &key {
        Some(k) => text.replace(k.as_str(), "[API key]"),
        None => text,
    };
    ask(
        transport,
        provider,
        ctx,
        "This is a connection test.",
        &ping,
    )
    .map(|_| {
        format!(
            "{} answered: the connection to {} works with the model {}.",
            provider.name,
            host_of(&provider.base_url),
            provider.model
        )
    })
    .map_err(hide)
}
