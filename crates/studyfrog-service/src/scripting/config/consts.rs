//! The fixed name of the scripts file and the timeout limits a job may ask for.

/// The configuration file inside the scripts folder.
pub const CONFIG_FILE: &str = "scripts.toml";
/// Seconds a job may run when its entry names no timeout.
pub const DEFAULT_TIMEOUT_SECS: u64 = 60;
/// The longest timeout an entry may ask for (one hour).
pub const MAX_TIMEOUT_SECS: u64 = 3600;
