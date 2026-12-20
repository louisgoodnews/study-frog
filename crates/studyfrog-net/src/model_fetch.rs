//! Fetching a [`Plan`] into a folder, only after the user has confirmed it (TASK-0298, STORY-0321, STORY-0325). A file is
//! written under `<name>.part` and renamed to its name only after its SHA-256 matches, so a partial or wrong file is never
//! in use. An interrupted `.part` resumes on the next call; a `.part` with a wrong digest is discarded and fetched again.
//! A failed download is retried under the policy (`fetch_retry`).

use std::fs;
use std::path::Path;

use crate::fetch_retry::{DEFAULT_POLICY, RetryPolicy, is_retryable, retry_fetch, wait};
use crate::model_download::{DownloadProgress, download_attempt, verify_file_sha256};
use crate::model_plan::{Plan, PlanFile};

/// Fetches every file of `plan` into `dir`, retrying failed downloads under [`DEFAULT_POLICY`]. `confirm` is asked
/// first, with the whole plan (its title, source and sizes); when it answers no, nothing is contacted and nothing is
/// written. `on_progress` receives the file name and progress.
pub fn fetch_confirmed<C, F>(
    plan: &Plan,
    dir: &Path,
    confirm: C,
    on_progress: F,
) -> Result<(), String>
where
    C: FnOnce(&Plan) -> bool,
    F: FnMut(&str, DownloadProgress),
{
    fetch_confirmed_with(plan, dir, confirm, on_progress, DEFAULT_POLICY)
}

/// As [`fetch_confirmed`], with the retry `policy` given by the caller.
pub fn fetch_confirmed_with<C, F>(
    plan: &Plan,
    dir: &Path,
    confirm: C,
    mut on_progress: F,
    policy: RetryPolicy,
) -> Result<(), String>
where
    C: FnOnce(&Plan) -> bool,
    F: FnMut(&str, DownloadProgress),
{
    if !confirm(plan) {
        return Err("the download was not confirmed".to_string());
    }
    fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    for file in &plan.files {
        fetch_one(file, dir, &mut on_progress, policy)?;
    }
    Ok(())
}

/// Brings one file into `dir` with its digest checked. A file already there with the digest is kept.
fn fetch_one<F>(
    file: &PlanFile,
    dir: &Path,
    on_progress: &mut F,
    policy: RetryPolicy,
) -> Result<(), String>
where
    F: FnMut(&str, DownloadProgress),
{
    let dest = dir.join(&file.name);
    let part = dir.join(format!("{}.part", file.name));
    if verify_file_sha256(&dest, &file.sha256).unwrap_or(false) {
        return Ok(());
    }
    if fs::metadata(&part).is_ok_and(|m| m.len() == file.expected_bytes) {
        if verify_file_sha256(&part, &file.sha256).unwrap_or(false) {
            return finish(&part, &dest, &file.name);
        }
        let _ = fs::remove_file(&part);
    }
    retry_fetch(policy, wait, is_retryable, |_| {
        download_attempt(&file.url, &part, Some(&file.sha256), |p| {
            on_progress(&file.name, p)
        })
        .map(|_| ())
    })
    .map_err(|e| format!("{}: {e}", file.name))?;
    finish(&part, &dest, &file.name)
}

/// Moves a checked `.part` file to its final name, where the loader reads it.
fn finish(part: &Path, dest: &Path, name: &str) -> Result<(), String> {
    fs::rename(part, dest).map_err(|e| format!("{name}: cannot finish the file: {e}"))
}
