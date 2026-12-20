//! A runtime or model download is retried after a dropped connection or a wrong digest, and the final file appears only
//! once its digest matches (STORY-0325). The server is a local scripted listener; no real network is used.

#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use studyfrog_net::fetch_retry::RetryPolicy;
use studyfrog_net::model_download::compute_sha256_hex;
use studyfrog_net::model_fetch::fetch_confirmed_with;
use studyfrog_net::model_plan::{Plan, PlanFile};

/// One scripted answer: a 200 with this body, or a connection closed without any answer.
#[derive(Clone, Copy)]
enum Step {
    Body(&'static [u8]),
    Drop,
}

/// Serves the scripted answers in order, one per connection. Returns the URL and the count of connections accepted.
fn serve(steps: Vec<Step>) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&count);
    std::thread::spawn(move || {
        for step in steps {
            let (mut conn, _) = listener.accept().unwrap();
            seen.fetch_add(1, Ordering::SeqCst);
            let mut buf = [0u8; 2048];
            let _ = conn.read(&mut buf);
            if let Step::Body(body) = step {
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                conn.write_all(head.as_bytes()).unwrap();
                conn.write_all(body).unwrap();
            }
        }
    });
    (format!("http://{addr}/runtime.bin"), count)
}

fn fresh_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("studyfrog_retry_{}_{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn plan(url: String, payload: &[u8], sha256: String) -> Plan {
    Plan {
        title: "retry test".to_string(),
        source_host: "127.0.0.1".to_string(),
        files: vec![PlanFile {
            name: "runtime.bin".to_string(),
            url,
            expected_bytes: payload.len() as u64,
            sha256,
        }],
    }
}

fn policy(attempts: u32) -> RetryPolicy {
    RetryPolicy {
        attempts,
        pause: Duration::ZERO,
        cap: Duration::ZERO,
    }
}

#[test]
fn a_wrong_digest_is_retried_and_the_right_file_lands() {
    const GOOD: &[u8] = b"runtime archive bytes, the right ones";
    let (url, count) = serve(vec![
        Step::Body(b"corrupted first answer"),
        Step::Body(GOOD),
    ]);
    let dir = fresh_dir("digest");
    let p = plan(url, GOOD, compute_sha256_hex(GOOD));

    fetch_confirmed_with(&p, &dir, |_| true, |_, _| {}, policy(3)).expect("second try succeeds");

    assert_eq!(count.load(Ordering::SeqCst), 2);
    assert_eq!(fs::read(dir.join("runtime.bin")).unwrap(), GOOD);
    assert!(!dir.join("runtime.bin.part").exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_dropped_connection_is_retried() {
    const GOOD: &[u8] = b"runtime archive after a dropped connection";
    let (url, count) = serve(vec![Step::Drop, Step::Body(GOOD)]);
    let dir = fresh_dir("drop");
    let p = plan(url, GOOD, compute_sha256_hex(GOOD));

    fetch_confirmed_with(&p, &dir, |_| true, |_, _| {}, policy(3)).expect("second try succeeds");

    assert_eq!(count.load(Ordering::SeqCst), 2);
    assert_eq!(fs::read(dir.join("runtime.bin")).unwrap(), GOOD);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn when_every_try_fails_no_final_file_is_left_and_the_error_says_the_count() {
    const GOOD: &[u8] = b"the file the plan expects";
    let (url, count) = serve(vec![Step::Body(b"wrong one"), Step::Body(b"wrong two")]);
    let dir = fresh_dir("exhaust");
    let p = plan(url, GOOD, compute_sha256_hex(GOOD));

    let err =
        fetch_confirmed_with(&p, &dir, |_| true, |_, _| {}, policy(3)).expect_err("all tries fail");

    // A digest mismatch is retried once only (DEC-0118), so two connections are the whole budget.
    assert_eq!(count.load(Ordering::SeqCst), 2);
    assert!(err.starts_with("runtime.bin: "), "{err}");
    assert!(err.ends_with("(after 2 tries)"), "{err}");
    assert!(!dir.join("runtime.bin").exists());
    assert!(!dir.join("runtime.bin.part").exists());
    let _ = fs::remove_dir_all(dir);
}
