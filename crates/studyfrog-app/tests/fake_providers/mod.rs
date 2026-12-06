#![allow(dead_code, unused_imports, clippy::unwrap_used, clippy::expect_used)] // shared fake-provider helpers
//! Helpers for the provider tests: a scripted HTTP server on 127.0.0.1, a worker holding a saved
//! connection to it, and the provider and chat calls the tests make. No real endpoint is contacted.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread::JoinHandle;

use studyfrog_agent::provider::{Message, Protocol, Provider, Role, default_models};
use studyfrog_ui::agent_conn_test::TestMsg;
use studyfrog_ui::agent_mcp_types::AgentEffect;
use studyfrog_ui::agent_types::{AgentMsg, ChatPurpose};
use studyfrog_ui::effect::{Effect, EffectAssistant};
use studyfrog_ui::exec::{Worker, execute, worker_new};
use studyfrog_ui::msg::Msg;

pub const KEY: &str = "sk-fake-server-777";
const NOW: i64 = 1_700_000_000_000_000_000;

/// Read one HTTP request, including its body as announced by `Content-Length`.
pub fn read_request(conn: &mut std::net::TcpStream) -> String {
    let (mut seen, mut buf) = (Vec::new(), [0_u8; 4096]);
    loop {
        let n = conn.read(&mut buf).unwrap();
        seen.extend_from_slice(&buf[..n]);
        let text = String::from_utf8_lossy(&seen).into_owned();
        let Some((head, rest)) = text.split_once("\r\n\r\n") else {
            continue;
        };
        let want: usize = head
            .lines()
            .find_map(|l| {
                l.to_lowercase()
                    .strip_prefix("content-length:")
                    .map(|v| v.trim().parse().unwrap())
            })
            .unwrap_or(0);
        if rest.len() >= want || n == 0 {
            return text;
        }
    }
}

/// Answer each request in turn with (status line, body); returns the address and the requests.
pub fn serve(replies: Vec<(&'static str, String)>) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = format!("http://{}", listener.local_addr().unwrap());
    let handle = std::thread::spawn(move || {
        let mut seen = Vec::new();
        for (status, body) in replies {
            let (mut conn, _) = listener.accept().unwrap();
            seen.push(read_request(&mut conn));
            let reply = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            conn.write_all(reply.as_bytes()).unwrap();
        }
        seen
    });
    (addr, handle)
}

/// A worker whose saved connection to `p` uses `KEY`.
pub fn worker_with(label: &str, p: &Provider) -> Worker {
    let dir = std::env::temp_dir().join(format!("sf-fake-provider-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut w = worker_new(Some(dir));
    w.transport = Some(studyfrog_net::send);
    let save = Effect::Assistant(EffectAssistant::SaveConnection {
        provider: p.clone(),
        key: Some(KEY.into()),
    });
    let saved = format!("{:?}", execute(&mut w, save, NOW));
    assert!(saved.contains("Saved(Ok"), "{saved}");
    w
}

/// A provider of this protocol, served at `base_url`.
pub fn provider(protocol: Protocol, base_url: &str) -> Provider {
    Provider {
        name: format!("{protocol:?}"),
        protocol,
        base_url: base_url.into(),
        model: default_models(protocol)[0].into(),
        allowed: true,
    }
}

/// Ask the provider one question for `purpose` and return the reply message.
pub fn chat(w: &mut Worker, p: &Provider, purpose: ChatPurpose) -> Msg {
    let messages = vec![Message {
        role: Role::User,
        content: "What is spacing?".into(),
    }];
    let effect = Effect::Assistant(EffectAssistant::AgentChat {
        provider: p.clone(),
        system: "Examiner".into(),
        messages,
        purpose,
    });
    execute(w, effect, NOW).pop().unwrap()
}

/// Run the connection test; `Ok` carries the success text, `Err` the failure.
pub fn tested(w: &mut Worker, p: &Provider) -> Result<String, String> {
    match execute(
        w,
        Effect::Agent(AgentEffect::TestConnection(p.clone())),
        NOW,
    )
    .pop()
    {
        Some(Msg::Agent(AgentMsg::Test(TestMsg::Done(_, r)))) => r,
        other => panic!("unexpected {other:?}"),
    }
}

/// A Gemini `generateContent` response carrying `text`.
pub fn gemini_body(text: &str) -> String {
    format!(
        r#"{{"candidates":[{{"content":{{"role":"model","parts":[{{"text":"{text}"}}]}},"finishReason":"STOP"}}]}}"#
    )
}

/// A DeepSeek chat-completion response carrying `text`, with hidden reasoning.
pub fn deepseek_body(text: &str) -> String {
    format!(
        r#"{{"choices":[{{"message":{{"role":"assistant","content":"{text}","reasoning_content":"hidden"}}}}]}}"#
    )
}
