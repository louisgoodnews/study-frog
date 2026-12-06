//! Shared setup for the MiniLM tests: where the model lives, loading it, and a comparison builder.

use std::path::PathBuf;

use studyfrog_candle::minilm::{Minilm, minilm_load};
use studyfrog_slm::score::Comparison;

pub(super) fn model_dir() -> PathBuf {
    std::env::var_os("STUDYFROG_MODEL_DIR").map_or_else(
        || {
            let home = std::env::var("HOME").unwrap_or_default();
            PathBuf::from(home).join(".local/share/studyfrog/models/all-MiniLM-L6-v2")
        },
        PathBuf::from,
    )
}

pub(super) fn load() -> Option<Minilm> {
    let dir = model_dir();
    if !dir.join("model.safetensors").exists() {
        println!("SKIPPED: no model in {}", dir.display());
        return None;
    }
    Some(minilm_load(&dir).unwrap())
}

pub(super) fn rss_mb() -> f64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let kb = s
        .lines()
        .find_map(|l| l.strip_prefix("VmRSS:"))
        .and_then(|v| v.trim().trim_end_matches("kB").trim().parse::<f64>().ok());
    kb.unwrap_or(0.0) / 1024.0
}

pub(super) fn cmp<'a>(reference: &'a str, answer: &'a str) -> Comparison<'a> {
    Comparison {
        reference,
        answer,
        accepted: &[],
        rubric: &[],
        min_score: 0.7,
    }
}
