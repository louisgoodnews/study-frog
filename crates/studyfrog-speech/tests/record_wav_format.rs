//! The WAV bytes the recorder writes: a 44-byte RIFF header for 16 kHz mono 16-bit PCM, then little-endian samples.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use studyfrog_speech::record_format::TARGET_RATE;
use studyfrog_speech::record_resample::{to_pcm16, to_target_rate};
use studyfrog_speech::record_wav::{encode_wav, write_wav};
use studyfrog_speech::wav::parse;

fn field_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

fn field_u16(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap())
}

#[test]
fn header_declares_16khz_mono_16bit_pcm() {
    let samples = [0i16, 1000, -1000, i16::MAX];
    let bytes = encode_wav(&samples, TARGET_RATE);
    assert_eq!(bytes.len(), 44 + 2 * samples.len());
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(field_u32(&bytes, 4), 36 + 8);
    assert_eq!(&bytes[8..12], b"WAVE");
    assert_eq!(&bytes[12..16], b"fmt ");
    assert_eq!(field_u32(&bytes, 16), 16);
    assert_eq!(field_u16(&bytes, 20), 1, "PCM");
    assert_eq!(field_u16(&bytes, 22), 1, "mono");
    assert_eq!(field_u32(&bytes, 24), 16_000);
    assert_eq!(field_u32(&bytes, 28), 32_000, "byte rate");
    assert_eq!(field_u16(&bytes, 32), 2, "block align");
    assert_eq!(field_u16(&bytes, 34), 16, "bits per sample");
    assert_eq!(&bytes[36..40], b"data");
    assert_eq!(field_u32(&bytes, 40), 8);
}

#[test]
fn samples_round_trip_through_the_adapter_reader() {
    let samples = [0i16, 1, -1, 12_345, -32_768, 32_767];
    let clip =
        parse(&encode_wav(&samples, TARGET_RATE)).expect("the adapter reads the recorder's file");
    assert_eq!(clip.sample_rate, 16_000);
    assert_eq!(clip.samples, samples);
}

#[test]
fn write_wav_puts_the_same_bytes_on_disk() {
    let dir = std::env::temp_dir().join(format!("studyfrog-record-wav-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("answer.wav");
    let samples = [5i16, -5, 500];
    write_wav(&path, &samples, TARGET_RATE).unwrap();
    assert_eq!(
        std::fs::read(&path).unwrap(),
        encode_wav(&samples, TARGET_RATE)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn resampling_48khz_to_16khz_gives_a_third_of_the_samples_at_the_same_level() {
    let input = vec![0.5f32; 4_800];
    let out = to_target_rate(&input, 48_000);
    assert_eq!(out.len(), 1_600);
    assert!(out.iter().all(|s| (s - 0.5).abs() < 1e-6));
    assert_eq!(to_pcm16(&[1.5, -1.5, 0.0]), vec![i16::MAX, -i16::MAX, 0]);
}
