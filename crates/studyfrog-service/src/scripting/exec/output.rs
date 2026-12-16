//! Collects one output stream of a child on a thread of its own, keeping at most `MAX_OUTPUT` bytes.

use std::io::Read;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use super::limits::MAX_OUTPUT;

/// The output buffer shared between the reader thread and the caller.
pub(super) type Shared = Arc<Mutex<Vec<u8>>>;

/// Read `stream` into a shared buffer on a thread of its own; `done` is told when it ends.
pub(super) fn drain(stream: Option<impl Read + Send + 'static>, done: Sender<()>) -> Shared {
    let kept: Shared = Arc::new(Mutex::new(Vec::new()));
    let buf = kept.clone();
    std::thread::spawn(move || {
        let mut chunk = [0u8; 8192];
        let Some(mut s) = stream else {
            let _ = done.send(());
            return;
        };
        while let Ok(n) = s.read(&mut chunk) {
            if n == 0 {
                break;
            }
            if let Ok(mut b) = buf.lock() {
                let room = MAX_OUTPUT.saturating_sub(b.len()).min(n);
                b.extend_from_slice(&chunk[..room]);
            }
        }
        let _ = done.send(());
    });
    kept
}

/// The buffer's contents as lossy UTF-8; empty when the buffer cannot be locked.
pub(super) fn text(buf: &Shared) -> String {
    buf.lock()
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}
