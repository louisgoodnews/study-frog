//! Research spike (STORY-0262, EPIC-083): greedy Whisper transcription on candle, CPU only.
//!
//! Usage: speech-spike <model-dir> <de|en> <clip.wav>...
//! The model directory holds `config.json`, `tokenizer.json` and `model.safetensors` (openai/whisper-small).
//! Prints one `clip=` line per file (audio seconds, processing seconds, text), then one `run=` summary line
//! with total audio, total processing time, real-time factor, model load time and the process's peak
//! resident set (VmHWM from /proc/self/status, the kernel's own high-water mark).

mod decode;
mod mel;

use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::whisper::{Config, model::Whisper, N_FRAMES, N_SAMPLES, SAMPLE_RATE};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// The result type of the spike's commands, with a boxed error.
type Res<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// Runs the speech spike from the command line arguments and reports its timing.
fn main() -> Res<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        return Err("usage: speech-spike <model-dir> <de|en> <clip.wav>...".into());
    }
    let dir = PathBuf::from(&args[1]);
    let lang = args[2].as_str();
    let clips = &args[3..];

    let device = Device::Cpu;
    let started = Instant::now();
    let config: Config = serde_json::from_str(&std::fs::read_to_string(dir.join("config.json"))?)?;
    let tokenizer = tokenizers::Tokenizer::from_file(dir.join("tokenizer.json"))?;
    // Safe read into memory (no mmap, so no `unsafe`). The file is dropped after the weights are copied.
    let weights = std::fs::read(dir.join("model.safetensors"))?;
    let vb = VarBuilder::from_buffered_safetensors(weights, DType::F32, &device)?;
    let mut model = Whisper::load(&vb, config.clone())?;
    drop(vb);
    let load_s = started.elapsed().as_secs_f64();

    let filters = mel::mel_filters(config.num_mel_bins, 400, SAMPLE_RATE as f64);
    let lang_token = format!("<|{lang}|>");

    let (mut total_audio, mut total_proc) = (0f64, 0f64);
    for clip in clips {
        let samples = read_wav_mono_16k(Path::new(clip))?;
        let audio_s = samples.len() as f64 / SAMPLE_RATE as f64;
        let t0 = Instant::now();
        let mut padded = samples;
        padded.resize(N_SAMPLES, 0.0);
        let mel_vec = candle_transformers::models::whisper::audio::pcm_to_mel(&config, &padded, &filters);
        // candle pads the spectrogram to its own chunk multiple (4500 frames here); the encoder takes 3000.
        let frames = mel_vec.len() / config.num_mel_bins;
        let mel = Tensor::from_vec(mel_vec, (1, config.num_mel_bins, frames), &device)?.narrow(2, 0, N_FRAMES)?;
        let text = decode::transcribe(&mut model, &tokenizer, &mel, &lang_token, &device)?;
        let proc_s = t0.elapsed().as_secs_f64();
        total_audio += audio_s;
        total_proc += proc_s;
        println!("clip={} audio_s={audio_s:.2} proc_s={proc_s:.3} rtf={:.3} text={text}", basename(clip), proc_s / audio_s);
    }
    println!(
        "run=lang:{lang} clips:{} audio_s={total_audio:.2} proc_s={total_proc:.3} rtf={:.4} load_s={load_s:.3} peak_rss_kib={}",
        clips.len(),
        total_proc / total_audio,
        peak_rss_kib()
    );
    Ok(())
}

/// The last part of a slash-separated path.
fn basename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

/// Reads a 16 kHz mono WAV (integer or float samples) into f32 in [-1, 1].
fn read_wav_mono_16k(path: &Path) -> Res<Vec<f32>> {
    let mut reader = hound::WavReader::open(path)?;
    let spec = reader.spec();
    if spec.sample_rate as usize != SAMPLE_RATE || spec.channels != 1 {
        return Err(format!("{}: expected 16 kHz mono, got {} Hz {} ch", path.display(), spec.sample_rate, spec.channels).into());
    }
    let samples = match spec.sample_format {
        hound::SampleFormat::Float => reader.samples::<f32>().collect::<Result<Vec<_>, _>>()?,
        hound::SampleFormat::Int => {
            let scale = (1u64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .map(|s| s.map(|v| v as f32 / scale))
                .collect::<Result<Vec<_>, _>>()?
        }
    };
    Ok(samples)
}

/// The peak resident memory of this process in KiB, read from the process status file.
fn peak_rss_kib() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse().ok())
        })
        .unwrap_or(0)
}
