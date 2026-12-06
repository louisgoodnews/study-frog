//! The idle clock of the supervisor: when the last activity was, and how long is left before shutdown.

use super::SidecarSupervisor;

/// Record user or API activity at the given timestamp in seconds.
///
/// Updates `last_activity_secs` to prevent idle timeout from expiring.
pub fn record_activity(supervisor: &mut SidecarSupervisor, now_secs: u64) {
    supervisor.last_activity_secs = supervisor.last_activity_secs.max(now_secs);
}

/// Check if the supervisor has been idle longer than its configured timeout threshold.
pub fn is_idle_expired(supervisor: &SidecarSupervisor, now_secs: u64) -> bool {
    if supervisor.idle_timeout_secs == 0 {
        return false;
    }
    now_secs.saturating_sub(supervisor.last_activity_secs) >= supervisor.idle_timeout_secs
}

/// Number of seconds remaining until idle shutdown at `now_secs`.
///
/// Returns 0 if already expired or if idle timeout is disabled.
pub fn remaining_idle_secs(supervisor: &SidecarSupervisor, now_secs: u64) -> u64 {
    if supervisor.idle_timeout_secs == 0 {
        return 0;
    }
    let elapsed = now_secs.saturating_sub(supervisor.last_activity_secs);
    supervisor.idle_timeout_secs.saturating_sub(elapsed)
}
