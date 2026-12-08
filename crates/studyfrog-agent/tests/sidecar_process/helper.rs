//! A helper child process for the sidecar process tests. It is this test binary run with an environment
//! variable that picks the behaviour, so the tests need no operating-system tools (`cat`, `sleep`).
#![allow(clippy::expect_used)] // tests may panic on failure

use std::io::Read;
use std::time::Duration;

use studyfrog_agent::sidecar_types::{SidecarConfig, new_sidecar_config};

const MODE: &str = "STUDYFROG_SIDECAR_PROCESS_HELPER";

/// A sidecar configuration whose process is this test binary running the helper in `mode`:
/// `stdin` reads standard input until it closes, `sleep` sleeps for 60 seconds.
pub fn config(mode: &str) -> SidecarConfig {
    let exe = std::env::current_exe().expect("test binary path");
    let mut cfg = new_sidecar_config(&exe.to_string_lossy(), "");
    cfg.extra_args = vec![
        "--exact".into(),
        "helper::sidecar_helper_child".into(),
        "--test-threads=1".into(),
    ];
    cfg.env_vars = vec![(MODE.into(), mode.into())];
    cfg
}

#[test]
#[allow(clippy::disallowed_methods)]
fn sidecar_helper_child() {
    match std::env::var(MODE).as_deref() {
        Ok("stdin") => {
            let _ = std::io::stdin().read_to_end(&mut Vec::new());
        }
        Ok("sleep") => std::thread::sleep(Duration::from_secs(60)),
        _ => {}
    }
}
