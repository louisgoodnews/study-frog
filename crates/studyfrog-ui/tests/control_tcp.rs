//! The loopback control listener with its token (ADR 0017): the Windows transport, tested on every platform.
//! A request with the right token is answered; a wrong token gets nothing; the endpoint published in
//! `run/control.json` reads back and is removed when the instance stops.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

mod common;
mod control_common;

use control_common::*;
use studyfrog_ui::control_client::{exchange, request_line};
use studyfrog_ui::control_socket::{Endpoint, bind_loopback, endpoint_from_meta, publish, serve};

#[test]
fn a_loopback_listener_answers_only_a_client_with_the_token() {
    let (vault, home) = (sample_vault("ctl-tcp"), temp_dir("ctl-tcp-home"));
    let (run, logs) = (home.path.join("run"), home.path.join("logs"));
    let mut e = engine(&vault.path, &logs, policy_default());
    let (listener, endpoint) = bind_loopback().unwrap();
    assert!(endpoint.address.starts_with("127.0.0.1:"), "{endpoint:?}");
    let token = endpoint.token.clone().expect("a token is issued");
    assert_eq!(token.len(), 64);
    let (inbox, jobs) = channel();
    serve(
        listener,
        conn_ctx(inbox.clone(), &logs, || {}),
        Some(token.clone()),
    );

    let good = endpoint.clone();
    let wrong = Endpoint {
        address: endpoint.address.clone(),
        token: Some("not-the-token".into()),
    };
    let client = std::thread::spawn(move || {
        let mut out = Vec::new();
        let ok = exchange(
            &good,
            &request_line(&["nav".into(), "library".into()]),
            &mut out,
        )
        .unwrap();
        let mut refused = Vec::new();
        let refused_ok = exchange(
            &wrong,
            &request_line(&["nav".into(), "library".into()]),
            &mut refused,
        )
        .unwrap();
        inbox.send(Job::Quit).unwrap();
        (ok, String::from_utf8(out).unwrap(), refused_ok, refused)
    });
    engine_loop(&mut e, &jobs);
    let (ok, printed, refused_ok, refused) = client.join().unwrap();
    assert!(ok, "the right token is answered: {printed}");
    assert!(printed.contains("\"ok\":true"), "{printed}");
    assert!(!refused_ok, "a wrong token is not a success");
    assert!(refused.is_empty(), "a wrong token gets no answer");
    drop(run);
}

#[test]
fn the_published_endpoint_reads_back_and_is_removed_on_stop() {
    let home = temp_dir("ctl-tcp-meta");
    let run = home.path.join("run");
    std::fs::create_dir_all(&run).unwrap();
    let (_listener, endpoint) = bind_loopback().unwrap();
    let guard = publish(&run, "window", None, 7, &endpoint).unwrap();
    assert_eq!(endpoint_from_meta(&run).unwrap(), endpoint);
    let meta = run.join("control.json");
    assert!(meta.exists());
    drop(guard);
    assert!(!meta.exists(), "the endpoint is removed with the instance");
}
