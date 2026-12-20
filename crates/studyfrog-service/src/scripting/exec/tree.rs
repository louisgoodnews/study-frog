//! The platform boundary of a script run: how the child is started so that its whole tree can be
//! killed, and how that tree is killed. Unix uses a process group; Windows uses `taskkill /T`.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub use unix::{kill_tree, prepare};
#[cfg(windows)]
pub use windows::{kill_tree, prepare};

/// Set the command up before it starts. Other platforms have no tree kill, so nothing is needed.
#[cfg(not(any(unix, windows)))]
pub fn prepare(_: &mut std::process::Command) {}

/// Kill the child, the only process this platform can reach.
#[cfg(not(any(unix, windows)))]
pub fn kill_tree(child: &mut std::process::Child) {
    let _ = child.kill();
}
