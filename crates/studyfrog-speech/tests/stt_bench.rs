//! Offline latency benchmark for 10-second 16 kHz speech pipeline on `LODEGO_PROPT-IT` (EPIC-083).
//! Measures resample/encode/load/discard + push-to-talk dispatch latency, and real sherpa-onnx transcription if
//! external weights are present in `%LOCALAPPDATA%\studyfrog\models\speech\`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Instant;

use studyfrog_speech::choice::SpeechModel;
use studyfrog_speech::ptt_perform::{Recorder, Transcriber, perform};
use studyfrog_speech::ptt_state::{PttCommand, PttEvent};
use studyfrog_speech::record_background::record_with;
use studyfrog_speech::record_format::TARGET_RATE;
use studyfrog_speech::record_outcome::RecordOutcome;
use studyfrog_speech::record_resample::{to_pcm16, to_target_rate};
use studyfrog_speech::record_wav::{encode_wav, write_wav};
use studyfrog_speech::runtime_layout::stt_paths_at;
use studyfrog_speech::stt_args::Language;
use studyfrog_speech::stt_fault::SttFault;
use studyfrog_speech::stt_model::files_present;
use studyfrog_speech::stt_run::{Transcript, transcribe};
use studyfrog_speech::wav::parse;

struct FakeRecorder {
    wav: PathBuf,
}

impl Recorder for FakeRecorder {
    fn start(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn stop(&mut self) -> Result<Option<PathBuf>, String> {
        Ok(Some(self.wav.clone()))
    }
}

struct FakeTranscriber;

impl Transcriber for FakeTranscriber {
    fn transcribe(&mut self, wav: &std::path::Path) -> Result<Transcript, SttFault> {
        let bytes = std::fs::read(wav).unwrap();
        let clip = parse(&bytes).unwrap();
        assert_eq!(clip.sample_rate, TARGET_RATE);
        Ok(Transcript {
            text: "benchmark ok".to_owned(),
            model: SpeechModel::Parakeet,
            fallback: false,
        })
    }
}

#[test]
#[ignore = "reference machine benchmark (cargo test --release -p studyfrog-speech --test stt_bench -- --ignored --nocapture)"]
fn bench_10s_speech_pipeline_and_optional_real_runtime() {
    let dir = std::env::temp_dir().join(format!("studyfrog-stt-bench-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // 10 s at 48 kHz sine-like signal -> 16 kHz mono WAV + load + <0.2s discard check.
    let samples_48k: Vec<f32> = (0..480_000)
        .map(|i| ((i as f32 * 0.03).sin()) * 0.25)
        .collect();
    let t0 = Instant::now();
    let resampled = to_target_rate(&samples_48k, 48_000);
    let pcm = to_pcm16(&resampled);
    let wav_bytes = encode_wav(&pcm, TARGET_RATE);
    let wav_path = dir.join("clip_10s.wav");
    write_wav(&wav_path, &pcm, TARGET_RATE).unwrap();
    let parsed = parse(&std::fs::read(&wav_path).unwrap()).unwrap();
    let pipeline_ms = t0.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(parsed.samples.len(), 160_000);
    assert_eq!(wav_bytes.len(), 44 + 160_000 * 2);

    // 0.1 s discard check.
    let discard_path = dir.join("short.wav");
    let t_disc = Instant::now();
    let (tx, rx) = mpsc::channel();
    tx.send(()).unwrap();
    let short = record_with(
        |audio_tx| {
            audio_tx.send(vec![0.1; 1_600]).unwrap();
            Ok(((), TARGET_RATE))
        },
        &discard_path,
        &rx,
    )
    .unwrap();
    let discard_ms = t_disc.elapsed().as_secs_f64() * 1000.0;
    assert!(matches!(short, RecordOutcome::TooShort { samples: 1_600 }));
    assert!(!discard_path.exists());

    // Push-to-talk start + release/dispatch latency with fake runtime.
    let mut rec = FakeRecorder {
        wav: wav_path.clone(),
    };
    let mut tr = FakeTranscriber;
    assert_eq!(
        perform(PttCommand::Start, &mut rec, &mut tr),
        PttEvent::Started(Ok(()))
    );
    let t_disp = Instant::now();
    let ev = perform(PttCommand::Finish(SpeechModel::Parakeet), &mut rec, &mut tr);
    let dispatch_ms = t_disp.elapsed().as_secs_f64() * 1000.0;
    assert!(matches!(ev, PttEvent::Finished(_)));

    println!(
        "stt_bench: 10s_resample_wav_roundtrip={pipeline_ms:.3} ms, discard_0.1s={discard_ms:.3} ms, ptt_fake_dispatch={dispatch_ms:.3} ms"
    );

    // Optional real sherpa-onnx transcription if installed in %LOCALAPPDATA%\studyfrog\models\speech\.
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let models_root = PathBuf::from(local).join("studyfrog").join("models");
        let paths = stt_paths_at(&models_root, cfg!(windows));
        let has_model = files_present(&paths, SpeechModel::Parakeet)
            || files_present(&paths, SpeechModel::Whisper);
        if paths.binary.is_file() && has_model {
            let real_wav = dir.join("real_10s.wav");
            write_wav(&real_wav, &pcm, TARGET_RATE).unwrap();
            let t_real = Instant::now();
            let res = transcribe(&paths, SpeechModel::Parakeet, Language::English, &real_wav);
            let real_ms = t_real.elapsed().as_secs_f64() * 1000.0;
            println!("stt_bench: real_runtime={real_ms:.1} ms, outcome={res:?}");
        } else {
            println!("skipped real runtime: weights not installed");
        }
    } else {
        println!("skipped real runtime: weights not installed");
    }

    let _ = std::fs::remove_dir_all(&dir);
}
