//! Resumable HTTP model downloader with SHA-256 integrity verification.
//!
//! Handles chunked downloading of large GGUF weights, HTTP `Range` resumption,
//! and streaming SHA-256 checksum computation.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use sha2::{Digest, Sha256};

mod fetch;
mod state;

pub use fetch::{download_attempt, download_resumable};
pub use state::{get_download_progress, init_download_state, update_download_bytes};

/// Progress metrics for an ongoing or completed model download.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DownloadProgress {
    /// Number of bytes downloaded to disk.
    pub downloaded_bytes: u64,
    /// Total expected bytes of the target file.
    pub total_bytes: u64,
    /// Completion percentage clamped to `0.0..=100.0`.
    pub percentage: f32,
}

/// Lifecycle status of a model download.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadStatus {
    /// Initialized but not yet running.
    Idle,
    /// Actively receiving chunks over the network.
    Downloading,
    /// Temporarily paused.
    Paused,
    /// Fully downloaded and verified.
    Completed,
    /// Aborted or failed.
    Failed,
}

/// State of an in-progress or completed model download.
#[derive(Debug, Clone, PartialEq)]
pub struct DownloadState {
    /// Model identifier.
    pub model_id: String,
    /// Remote URL.
    pub url: String,
    /// Destination path on local filesystem.
    pub target_path: String,
    /// Expected total size in bytes.
    pub total_bytes: u64,
    /// Bytes written to disk so far.
    pub downloaded_bytes: u64,
    /// Current download status.
    pub status: DownloadStatus,
    /// Error message if status is Failed.
    pub error: Option<String>,
}

/// Computes download progress given received and total bytes.
pub fn calculate_download_progress(downloaded_bytes: u64, total_bytes: u64) -> DownloadProgress {
    let percentage = if total_bytes == 0 {
        if downloaded_bytes > 0 { 100.0 } else { 0.0 }
    } else {
        ((downloaded_bytes as f64 / total_bytes as f64) * 100.0).clamp(0.0, 100.0) as f32
    };
    DownloadProgress {
        downloaded_bytes,
        total_bytes,
        percentage,
    }
}

/// Formats an HTTP `Range` header value starting from `start_byte`.
pub fn format_range_header(start_byte: u64) -> String {
    format!("bytes={start_byte}-")
}

/// Parses an HTTP `Content-Range` header value returning `Some((start_byte, total_bytes))`.
pub fn parse_content_range(header_val: &str) -> Option<(u64, u64)> {
    let s = header_val.trim();
    let s = s
        .strip_prefix("bytes ")
        .or_else(|| s.strip_prefix("BYTES "))
        .or_else(|| s.strip_prefix("bytes:"))
        .unwrap_or(s)
        .trim();
    let (range_str, total_str) = s.split_once('/')?;
    let (start_str, _) = range_str.split_once('-')?;
    Some((
        start_str.trim().parse().ok()?,
        total_str.trim().parse().ok()?,
    ))
}

/// Lower-case hexadecimal of `bytes`, two digits per byte.
fn hex_string(bytes: &[u8]) -> String {
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut acc, b| {
            use std::fmt::Write;
            let _ = write!(&mut acc, "{b:02x}");
            acc
        })
}

/// Computes the hexadecimal SHA-256 digest of in-memory `data`.
pub fn compute_sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex_string(&hasher.finalize())
}

/// Returns whether in-memory `data` matches `expected_hex` SHA-256 digest.
pub fn verify_sha256(data: &[u8], expected_hex: &str) -> bool {
    compute_sha256_hex(data).eq_ignore_ascii_case(expected_hex.trim())
}

/// Computes the hexadecimal SHA-256 digest of a file on disk.
pub fn compute_file_sha256_hex(path: &Path) -> Result<String, io::Error> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(hex_string(&hasher.finalize()))
}

/// Verifies whether the file at `path` matches `expected_hex` SHA-256 digest.
pub fn verify_file_sha256(path: &Path, expected_hex: &str) -> Result<bool, io::Error> {
    let actual = compute_file_sha256_hex(path)?;
    Ok(actual.eq_ignore_ascii_case(expected_hex.trim()))
}
