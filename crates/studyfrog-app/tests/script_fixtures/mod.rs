#![allow(dead_code, unused_imports, clippy::unwrap_used, clippy::expect_used)] // shared test fixtures

/// A `scripts.toml` with one event job, one scheduled job and one job whose path escapes the folder.
pub const CONFIG: &str = r#"
[[job]]
name = "on-create"
script = "on_create.py"
on = ["item_created"]
timeout = 30

[[job]]
name = "nightly"
script = "nightly.sh"
schedule = "0 3 * * *"
access = "write"

[[job]]
name = "broken"
script = "../outside.py"
"#;
