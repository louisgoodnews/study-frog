//! The network side of a model download: an HTTP GET with Range resumption, written to disk and verified.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use super::{
    DownloadProgress, calculate_download_progress, format_range_header, parse_content_range,
    verify_file_sha256,
};
use crate::fetch_retry::FetchFailure;

/// Opens the destination for the response: appended to when resuming (206), created afresh on success, else an error.
fn open_dest_for_status(
    status: u16,
    dest: &Path,
    content_range: Option<&str>,
    content_length: Option<&str>,
    existing_len: u64,
) -> Result<(File, u64, u64), FetchFailure> {
    if status == 206 {
        let f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(dest)
            .map_err(|e| FetchFailure::Local(format!("cannot open {dest:?}: {e}")))?;
        let total = content_range
            .and_then(parse_content_range)
            .map(|(_, tot)| tot)
            .unwrap_or(existing_len);
        Ok((f, existing_len, total))
    } else if (200..300).contains(&status) {
        let f = File::create(dest)
            .map_err(|e| FetchFailure::Local(format!("cannot create {dest:?}: {e}")))?;
        let total = content_length
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        Ok((f, 0, total))
    } else {
        Err(FetchFailure::Status(status))
    }
}

/// Downloads a remote file to `dest` with HTTP Range resumption and SHA-256 verification; the error is a message.
pub fn download_resumable<F>(
    url: &str,
    dest: &Path,
    expected_sha256: Option<&str>,
    on_progress: F,
) -> Result<DownloadProgress, String>
where
    F: FnMut(DownloadProgress),
{
    download_attempt(url, dest, expected_sha256, on_progress).map_err(|e| e.to_string())
}

/// One download try, with its failure kind so the retry policy can decide (DEC-0118).
pub fn download_attempt<F>(
    url: &str,
    dest: &Path,
    expected_sha256: Option<&str>,
    mut on_progress: F,
) -> Result<DownloadProgress, FetchFailure>
where
    F: FnMut(DownloadProgress),
{
    let existing_len = fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
    // No limit on the whole transfer: a model is hundreds of megabytes, and a total limit ends a healthy download
    // in mid-file. The limits are per phase instead, and a read that stalls for two minutes ends the attempt.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(30)))
        .timeout_recv_response(Some(Duration::from_secs(60)))
        .timeout_per_read(Some(Duration::from_secs(120)))
        .http_status_as_error(false)
        .build()
        .into();
    let mut req = agent.get(url);
    if existing_len > 0 {
        req = req.header("Range", &format_range_header(existing_len));
    }
    let mut resp = req
        .call()
        .map_err(|e| FetchFailure::Network(format!("GET {url} failed: {e}")))?;
    let status = resp.status().as_u16();
    let content_range = resp
        .headers()
        .get("content-range")
        .and_then(|v| v.to_str().ok());
    let content_length = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok());
    let (mut file, mut current, total) =
        open_dest_for_status(status, dest, content_range, content_length, existing_len)?;
    let mut reader = resp.body_mut().as_reader();
    let mut buf = [0u8; 32 * 1024];
    loop {
        let read = reader
            .read(&mut buf)
            .map_err(|e| FetchFailure::Network(format!("read error: {e}")))?;
        if read == 0 {
            break;
        }
        file.write_all(&buf[..read])
            .map_err(|e| FetchFailure::Local(format!("write error: {e}")))?;
        current += read as u64;
        on_progress(calculate_download_progress(current, total.max(current)));
    }
    file.flush()
        .map_err(|e| FetchFailure::Local(format!("flush error: {e}")))?;
    if let Some(expected) = expected_sha256 {
        let ok = verify_file_sha256(dest, expected)
            .map_err(|e| FetchFailure::Local(format!("checksum error: {e}")))?;
        if !ok {
            let _ = fs::remove_file(dest);
            return Err(FetchFailure::Digest(format!(
                "checksum mismatch for {dest:?}"
            )));
        }
    }
    Ok(calculate_download_progress(current, total.max(current)))
}
