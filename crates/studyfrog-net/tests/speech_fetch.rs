//! The speech downloads never leave a file in use unless its SHA-256 matches (STORY-0321): a wrong digest is discarded,
//! a partial `.part` file resumes and is then checked, and the final name appears only after the check.

#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use studyfrog_net::model_download::compute_sha256_hex;
use studyfrog_net::model_fetch::fetch_confirmed;
use studyfrog_net::model_plan::{Plan, PlanFile};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn fresh_dir() -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("studyfrog_fetch_{}_{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

/// Serves `payload` once on a local port, honouring a `Range` header with 206. Returns the URL and the server thread.
fn serve_once(payload: &'static [u8]) -> (String, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = std::thread::spawn(move || {
        let (mut conn, _) = listener.accept().unwrap();
        let mut buf = [0u8; 2048];
        let n = conn.read(&mut buf).unwrap();
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let start: usize = req
            .lines()
            .find(|l| l.to_lowercase().starts_with("range:"))
            .and_then(|l| l.split('=').nth(1))
            .and_then(|v| v.trim().trim_end_matches('-').parse().ok())
            .unwrap_or(0);
        let slice = &payload[start..];
        let head = if start > 0 {
            format!(
                "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{}/{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                payload.len() - 1,
                payload.len(),
                slice.len()
            )
        } else {
            format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                slice.len()
            )
        };
        conn.write_all(head.as_bytes()).unwrap();
        conn.write_all(slice).unwrap();
    });
    (format!("http://{addr}/voices.bin"), handle)
}

fn one_file_plan(url: String, payload: &[u8], sha256: String) -> Plan {
    Plan {
        title: "test".to_string(),
        source_host: "127.0.0.1".to_string(),
        files: vec![PlanFile {
            name: "voices.bin".to_string(),
            url,
            expected_bytes: payload.len() as u64,
            sha256,
        }],
    }
}

#[test]
fn a_wrong_digest_is_discarded_and_no_file_is_left_in_use() {
    static PAYLOAD: &[u8] = b"speech model bytes, wrong digest";
    let (url, server) = serve_once(PAYLOAD);
    let dir = fresh_dir();
    let plan = one_file_plan(url, PAYLOAD, "0".repeat(64));

    let res = fetch_confirmed(&plan, &dir, |_| true, |_, _| {});
    server.join().unwrap();

    assert!(res.is_err());
    assert!(
        !dir.join("voices.bin").exists(),
        "no final file after a failed check"
    );
    assert!(
        !dir.join("voices.bin.part").exists(),
        "the wrong .part is discarded"
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_matching_download_lands_under_its_final_name_only() {
    static PAYLOAD: &[u8] = b"speech model bytes, right digest";
    let (url, server) = serve_once(PAYLOAD);
    let dir = fresh_dir();
    let plan = one_file_plan(url, PAYLOAD, compute_sha256_hex(PAYLOAD));

    fetch_confirmed(&plan, &dir, |_| true, |_, _| {}).expect("download");
    server.join().unwrap();

    assert_eq!(fs::read(dir.join("voices.bin")).unwrap(), PAYLOAD);
    assert!(!dir.join("voices.bin.part").exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn an_interrupted_part_file_resumes_and_is_checked_before_it_is_used() {
    static PAYLOAD: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let (url, server) = serve_once(PAYLOAD);
    let dir = fresh_dir();
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("voices.bin.part"), &PAYLOAD[..10]).unwrap();
    let plan = one_file_plan(url, PAYLOAD, compute_sha256_hex(PAYLOAD));

    fetch_confirmed(&plan, &dir, |_| true, |_, _| {}).expect("resumed download");
    server.join().unwrap();

    assert_eq!(fs::read(dir.join("voices.bin")).unwrap(), PAYLOAD);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_declined_plan_writes_nothing_and_contacts_nobody() {
    let dir = fresh_dir();
    let plan = one_file_plan("http://127.0.0.1:1/none".to_string(), b"x", "0".repeat(64));

    let res = fetch_confirmed(&plan, &dir, |_| false, |_, _| {});

    assert!(res.is_err());
    assert!(!dir.exists());
}
