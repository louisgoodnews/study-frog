//! The runner against a fake runtime: a shell script that writes a WAV to `--output-filename`. The real binary is
//! exercised by `read_aloud_bench` (ignored by default). These tests pin the file-handling rules of STORY-0272.
#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use studyfrog_speech::model::MODEL_FILES;
use studyfrog_speech::runner::{SpeechError, SpeechPaths, synthesise};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "studyfrog-speech-run-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A mono 16-bit 24 kHz WAV of `samples` silent samples, as the runtime writes it.
fn wav_bytes(samples: u32) -> Vec<u8> {
    let data_len = samples * 2;
    let mut b = Vec::new();
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24_000u32.to_le_bytes());
    b.extend_from_slice(&48_000u32.to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    b.extend(std::iter::repeat_n(0u8, data_len as usize));
    b
}

/// Writes a fake runtime script into `dir`. `body` runs after the output path is known as `$OUT`.
fn fake_runtime(dir: &Path, body: &str) -> PathBuf {
    let script = dir.join("fake-tts");
    let mut f = File::create(&script).unwrap();
    writeln!(f, "#!/bin/sh").unwrap();
    writeln!(f, "for a in \"$@\"; do case \"$a\" in --output-filename=*) OUT=\"${{a#--output-filename=}}\";; esac; done").unwrap();
    writeln!(f, "{body}").unwrap();
    drop(f);
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    script
}

/// A model directory with the four files at their recorded sizes (sparse).
fn model_dir(dir: &Path) -> PathBuf {
    let model = dir.join("model");
    fs::create_dir_all(&model).unwrap();
    for file in &MODEL_FILES {
        File::create(model.join(file.name))
            .unwrap()
            .set_len(file.size.unwrap_or(1024))
            .unwrap();
    }
    model
}

fn paths(dir: &Path, binary: PathBuf) -> SpeechPaths {
    SpeechPaths {
        binary,
        lib_dir: dir.to_path_buf(),
        model_dir: model_dir(dir),
        work_dir: dir.join("work"),
    }
}

fn entries(dir: &Path) -> usize {
    fs::read_dir(dir).map(|d| d.count()).unwrap_or(0)
}

#[test]
fn a_read_returns_samples_and_leaves_the_work_directory_empty() {
    let dir = scratch("ok");
    // The fake runtime copies a fixture WAV to the path it is given, as the real runtime writes its output.
    let fixture = dir.join("fixture.wav");
    fs::write(&fixture, wav_bytes(2400)).unwrap();
    let bin = fake_runtime(&dir, &format!("cp '{}' \"$OUT\"", fixture.display()));
    let p = paths(&dir, bin);
    let clip = synthesise(&p, "The museum is open early each day.").unwrap();
    assert_eq!(clip.sample_rate, 24_000);
    assert_eq!(clip.samples.len(), 2400);
    assert_eq!(
        entries(&p.work_dir),
        0,
        "no audio file may remain after a read"
    );
}

#[test]
fn a_failed_run_still_leaves_no_file() {
    let dir = scratch("fail");
    let fixture = dir.join("fixture.wav");
    fs::write(&fixture, wav_bytes(10)).unwrap();
    let bin = fake_runtime(
        &dir,
        &format!("cp '{}' \"$OUT\"; echo boom >&2; exit 3", fixture.display()),
    );
    let p = paths(&dir, bin);
    let err = synthesise(&p, "Water boils at one hundred degrees.").unwrap_err();
    assert!(matches!(err, SpeechError::Runtime(_)), "got {err:?}");
    assert_eq!(entries(&p.work_dir), 0);
}

#[test]
fn a_missing_model_is_reported_without_running_the_runtime() {
    let dir = scratch("nomodel");
    let marker = dir.join("ran");
    let bin = fake_runtime(&dir, &format!("touch '{}'", marker.display()));
    let p = SpeechPaths {
        binary: bin,
        lib_dir: dir.clone(),
        model_dir: dir.join("empty-model"),
        work_dir: dir.join("work"),
    };
    let err = synthesise(&p, "Hello there.").unwrap_err();
    assert!(
        matches!(err, SpeechError::ModelMissing(ref name) if name == "model.onnx"),
        "got {err:?}"
    );
    assert!(
        !marker.exists(),
        "the runtime must not run when the model is missing"
    );
}

#[test]
fn text_that_the_runtime_would_read_as_a_flag_is_refused() {
    let dir = scratch("flag");
    let bin = fake_runtime(&dir, "exit 0");
    let p = paths(&dir, bin);
    assert!(matches!(
        synthesise(&p, "--help").unwrap_err(),
        SpeechError::BadText
    ));
    assert!(matches!(
        synthesise(&p, "   ").unwrap_err(),
        SpeechError::BadText
    ));
}
