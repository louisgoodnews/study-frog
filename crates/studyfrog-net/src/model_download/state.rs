//! The state of one model download as it progresses: bytes received, status and progress.

use super::{DownloadProgress, DownloadState, DownloadStatus, calculate_download_progress};

/// Initializes a new download state.
pub fn init_download_state(id: &str, url: &str, target: &str, total_bytes: u64) -> DownloadState {
    DownloadState {
        model_id: id.to_string(),
        url: url.to_string(),
        target_path: target.to_string(),
        total_bytes,
        downloaded_bytes: 0,
        status: DownloadStatus::Idle,
        error: None,
    }
}

/// Updates bytes downloaded and recalculates status.
pub fn update_download_bytes(state: &mut DownloadState, downloaded: u64) {
    state.downloaded_bytes = downloaded;
    state.status = if state.total_bytes > 0 && downloaded >= state.total_bytes {
        DownloadStatus::Completed
    } else {
        DownloadStatus::Downloading
    };
}

/// Returns progress for the given download state.
pub fn get_download_progress(state: &DownloadState) -> DownloadProgress {
    calculate_download_progress(state.downloaded_bytes, state.total_bytes)
}
