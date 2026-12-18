use super::*;

/// Write the CSV to the recorder's path and log the summary. A failed write is logged, not returned:
/// the window is closing and has nowhere to report it. The file is written even when no frame was drawn
/// (it then holds the header only).
pub fn finish(rec: Recorder) {
    let _timing = studyfrog_debugging::timed("frame_times", "write_csv");
    studyfrog_debugging::check(
        "frame_times",
        !rec.samples.is_empty(),
        "no frames were drawn while capturing",
    );
    let path_text = rec.path.display().to_string();
    let durations: Vec<u64> = rec.samples.iter().map(|s| s.frame_us).collect();
    match std::fs::write(&rec.path, csv(&rec.samples)) {
        Ok(()) => match summary(&durations) {
            Some(s) => studyfrog_logging::info!(
                median_us = %s.median_us,
                p95_us = %s.p95_us,
                worst_us = %s.worst_us,
                dropped = %rec.dropped,
                "wrote {} frames to {}",
                s.frames,
                path_text,
            ),
            None => log_header_only(&path_text),
        },
        Err(e) => log_write_failed(&path_text, &e),
    }
    studyfrog_debugging::checkpoint("frame_times", "capture finished");
}

/// Logs that no frames were drawn. One log call per function keeps `finish` simple.
pub(in super::super) fn log_header_only(path: &str) {
    studyfrog_logging::warn!("no frames drawn; wrote the header only to {path}");
}

/// Logs that the frame times could not be written.
pub(in super::super) fn log_write_failed(path: &str, e: &std::io::Error) {
    studyfrog_logging::error!("could not write frame times to {path}: {e}");
}
