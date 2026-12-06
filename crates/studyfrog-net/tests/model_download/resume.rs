//! Downloads from a one-shot local server: fresh, resumed, and refused on a checksum mismatch.

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;

use studyfrog_net::model_download::{compute_sha256_hex, download_resumable};

use super::temp_file_path;

fn serve_download(payload: &'static [u8]) -> (String, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = std::thread::spawn(move || {
        let (mut conn, _) = listener.accept().unwrap();
        let mut buf = [0u8; 2048];
        let n = conn.read(&mut buf).unwrap();
        let req = String::from_utf8_lossy(&buf[..n]);

        let range_header = req.lines().find(|l| l.to_lowercase().starts_with("range:"));
        if let Some(line) = range_header {
            let start: usize = line
                .split('=')
                .nth(1)
                .and_then(|v| v.trim_end_matches('-').parse().ok())
                .unwrap_or(0);
            let slice = &payload[start..];
            let end = payload.len() - 1;
            let total = payload.len();
            let header = format!(
                "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end}/{total}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                slice.len()
            );
            conn.write_all(header.as_bytes()).unwrap();
            conn.write_all(slice).unwrap();
        } else {
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                payload.len()
            );
            conn.write_all(header.as_bytes()).unwrap();
            conn.write_all(payload).unwrap();
        }
    });
    (format!("http://{addr}/model.gguf"), handle)
}

#[test]
fn test_download_resumable_fresh() {
    let payload = b"complete model weights binary content";
    let (url, server) = serve_download(payload);
    let dest = temp_file_path("fresh");
    let sha = compute_sha256_hex(payload);

    let mut recorded_bytes = 0;
    let res = download_resumable(&url, &dest, Some(&sha), |p| {
        recorded_bytes = p.downloaded_bytes;
    });

    server.join().unwrap();
    assert!(res.is_ok());
    assert_eq!(recorded_bytes, payload.len() as u64);
    assert_eq!(fs::read(&dest).unwrap(), payload);

    let _ = fs::remove_file(dest);
}

#[test]
fn test_download_resumable_resumption() {
    let payload = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let dest = temp_file_path("resume");
    // Pre-seed first 10 bytes
    fs::write(&dest, &payload[..10]).unwrap();

    let (url, server) = serve_download(payload);
    let sha = compute_sha256_hex(payload);

    let res = download_resumable(&url, &dest, Some(&sha), |_| {});

    server.join().unwrap();
    assert!(res.is_ok());
    assert_eq!(fs::read(&dest).unwrap(), payload);

    let _ = fs::remove_file(dest);
}

#[test]
fn test_download_resumable_checksum_mismatch() {
    let payload = b"model data";
    let (url, server) = serve_download(payload);
    let dest = temp_file_path("mismatch");
    let bad_sha = "0000000000000000000000000000000000000000000000000000000000000000";

    let res = download_resumable(&url, &dest, Some(bad_sha), |_| {});
    server.join().unwrap();
    assert!(res.is_err());
    assert!(res.unwrap_err().contains("checksum mismatch"));
    assert!(!dest.exists(), "a file with the wrong digest is removed");
}
