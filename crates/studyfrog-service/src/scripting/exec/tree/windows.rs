//! Windows: the script's process tree is killed with `taskkill /T`, which reaches the programs it started
//! while their parent processes still run. No Win32 call is made here, because `unsafe` is forbidden in
//! this workspace (P9); a job object would need one.

use std::process::{Child, Command, Stdio};

/// Nothing is needed before the start on Windows: the tree is found from the parent processes at the kill.
pub fn prepare(_: &mut Command) {}

/// Kill the child's process tree with `taskkill`, then the child itself.
pub fn kill_tree(child: &mut Child) {
    let pid = child.id().to_string();
    let _ = Command::new("taskkill")
        .args(["/T", "/F", "/PID", &pid])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
}
