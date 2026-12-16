//! The job's history: the recent app log lines that name its runs.

use std::path::Path;

use studyfrog_config::paths::LOG_TEXT_FILE;

use crate::logging::tail_lines;

/// The last `n` lines of the app log about this job's runs (their outcome lines name the job).
pub fn history(logs: &Path, job: &str, n: usize) -> Vec<String> {
    let needle = format!("script {job} ");
    let lines = tail_lines(&logs.join(LOG_TEXT_FILE), 2000).unwrap_or_default();
    let mut found: Vec<String> = lines.into_iter().filter(|l| l.contains(&needle)).collect();
    let keep = found.len().saturating_sub(n);
    found.drain(..keep);
    found
}
