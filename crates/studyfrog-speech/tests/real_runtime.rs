//! One read through the real sherpa-onnx release binary and the pinned Kokoro voice. Ignored by default: it needs the
//! runtime and the model on disk. Run with `cargo test -p studyfrog-speech -- --ignored` after setting
//! STUDYFROG_SPEECH_BIN, STUDYFROG_SPEECH_LIB, STUDYFROG_SPEECH_MODEL and STUDYFROG_SPEECH_WORK.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use studyfrog_speech::runner::{SpeechPaths, synthesise};

fn env_path(name: &str) -> PathBuf {
    PathBuf::from(std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set")))
}

#[test]
#[ignore = "needs the sherpa-onnx release and the Kokoro model on disk"]
fn reads_a_sentence_through_the_real_runtime_and_keeps_no_file() {
    let paths = SpeechPaths {
        binary: env_path("STUDYFROG_SPEECH_BIN"),
        lib_dir: env_path("STUDYFROG_SPEECH_LIB"),
        model_dir: env_path("STUDYFROG_SPEECH_MODEL"),
        work_dir: env_path("STUDYFROG_SPEECH_WORK"),
    };
    let clip = synthesise(
        &paths,
        "The museum is open early each day so guests can see the main hall first.",
    )
    .expect("read aloud through the real runtime");
    assert_eq!(clip.sample_rate, 24_000);
    assert!(
        clip.samples.len() > 24_000,
        "about a second of audio or more"
    );
    let leftover = std::fs::read_dir(&paths.work_dir)
        .map(|d| d.count())
        .unwrap_or(0);
    assert_eq!(leftover, 0, "no audio file may remain after a read");
}
