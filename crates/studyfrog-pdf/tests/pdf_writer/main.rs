#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Layout and PDF writer tests: golden layouts, proptest width bounds, text round-trip and multi-page stress.

mod golden;
mod props;
mod roundtrip;
mod stress;
