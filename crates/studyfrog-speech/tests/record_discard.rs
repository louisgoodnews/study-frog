//! The recording rules, run with a fake source so no microphone is needed: short recordings are discarded,
//! a missing device is an error value, and a long recording is written.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;
use std::sync::mpsc;

use studyfrog_speech::record_background::record_with;
use studyfrog_speech::record_error::RecordError;
use studyfrog_speech::record_outcome::RecordOutcome;

/// What a fake source returns: its stream guard and sample rate, or an error.
type Opened = Result<((), u32), RecordError>;

/// A stop signal that has already fired, as if the key was released at once.
fn released() -> mpsc::Receiver<()> {
    let (tx, rx) = mpsc::channel();
    tx.send(()).unwrap();
    rx
}

/// A fake source at `rate` that delivers `samples` mono samples and reports no error.
fn source(samples: usize, rate: u32) -> impl FnOnce(mpsc::Sender<Vec<f32>>) -> Opened {
    move |tx| {
        tx.send(vec![0.25; samples]).unwrap();
        Ok(((), rate))
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("studyfrog-record-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("recording.wav");
    let _ = std::fs::remove_file(&path);
    path
}

#[test]
fn recording_under_0_2_seconds_is_discarded_and_no_file_is_written() {
    let path = scratch("short");
    // 0.19 s at 16 kHz is 3 040 samples.
    let result = record_with(source(3_040, 16_000), &path, &released());
    assert!(
        matches!(result, Ok(RecordOutcome::TooShort { samples: 3_040 })),
        "{result:?}"
    );
    assert!(!path.exists());
}

#[test]
fn recording_of_exactly_0_2_seconds_is_kept() {
    let path = scratch("exact");
    let result = record_with(source(3_200, 16_000), &path, &released());
    assert!(
        matches!(result, Ok(RecordOutcome::Saved { samples: 3_200, .. })),
        "{result:?}"
    );
    assert!(path.is_file());
}

#[test]
fn duration_counts_samples_after_resampling_from_48khz() {
    let path = scratch("resampled");
    // 0.1 s at 48 kHz is 4 800 samples, which is 1 600 at 16 kHz: too short.
    let result = record_with(source(4_800, 48_000), &path, &released());
    assert!(
        matches!(result, Ok(RecordOutcome::TooShort { samples: 1_600 })),
        "{result:?}"
    );
}

#[test]
fn no_microphone_is_an_error_value_not_a_panic() {
    let path = scratch("nodevice");
    let open = |_tx: mpsc::Sender<Vec<f32>>| -> Opened { Err(RecordError::NoInputDevice) };
    let result = record_with(open, &path, &released());
    assert!(
        matches!(result, Err(RecordError::NoInputDevice)),
        "{result:?}"
    );
    assert!(!path.exists());
}

#[test]
fn a_denied_or_failed_device_is_reported_with_its_message() {
    let path = scratch("denied");
    let open = |_tx: mpsc::Sender<Vec<f32>>| -> Opened {
        Err(RecordError::Device("access denied".to_string()))
    };
    let result = record_with(open, &path, &released());
    let message = result.expect_err("a failed device is an error").to_string();
    assert!(message.contains("access denied"), "{message}");
}
