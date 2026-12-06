//! The semantic runtime against a real model (run with `-- --nocapture` to see the numbers).
//! The two heavy tests are ignored in debug builds; run them with `cargo test --release -p studyfrog-candle`.
//! Skips with a message when no model directory exists: set `STUDYFROG_MODEL_DIR` or install
//! all-MiniLM-L6-v2 under `~/.local/share/studyfrog/models/all-MiniLM-L6-v2`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)] // opt-in spike: prints its numbers

mod labelled;
mod latency;
mod quality;
mod support;
mod wiring;
