//! Unix: the script leads a process group of its own, so a kill reaches every program it started.

use std::process::{Child, Command};

/// Start the script in a process group of its own, so that a kill reaches the programs it started.
pub fn prepare(cmd: &mut Command) {
    std::os::unix::process::CommandExt::process_group(cmd, 0);
}

/// Kill the process group the child leads, then the child itself.
pub fn kill_tree(child: &mut Child) {
    let group = format!("-{}", child.id());
    let _ = Command::new("kill").args(["-KILL", "--", &group]).status();
    let _ = child.kill();
}
