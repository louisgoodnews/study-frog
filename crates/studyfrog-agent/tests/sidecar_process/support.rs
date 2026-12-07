//! The lock that serialises the tests which probe the default port range.

/// Tests that probe the default port range by binding each candidate take this lock, so one test's probe
/// cannot bind the port another test is checking at the same moment (the flake in TASK-0271's port test).
static PORT_PROBE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Holds the port probe lock for the length of one test.
pub fn port_probe_guard() -> std::sync::MutexGuard<'static, ()> {
    PORT_PROBE_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
