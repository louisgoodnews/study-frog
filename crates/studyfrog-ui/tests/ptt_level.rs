#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The level of a saved push-to-talk recording (STORY-0323): read from the 16-bit samples after the `data` chunk.

use studyfrog_ui::speech_choice::ptt_level::of_wav;

/// A minimal WAV header (44 bytes) followed by the given 16-bit samples.
fn wav(samples: &[i16]) -> Vec<u8> {
    let mut bytes = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 16]);
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&((samples.len() * 2) as u32).to_le_bytes());
    for s in samples {
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    bytes
}

#[test]
fn silence_has_zero_peak_and_rms() {
    let level = of_wav(&wav(&[0, 0, 0, 0])).unwrap();
    assert_eq!(level.samples, 4);
    assert_eq!(level.peak, 0);
    assert_eq!(level.rms, 0.0);
}

#[test]
fn peak_is_the_largest_absolute_sample() {
    let level = of_wav(&wav(&[100, -3000, 2000])).unwrap();
    assert_eq!(level.samples, 3);
    assert_eq!(level.peak, 3000);
}

#[test]
fn rms_of_a_constant_signal_is_its_magnitude() {
    let level = of_wav(&wav(&[300, -300, 300, -300])).unwrap();
    assert!((level.rms - 300.0).abs() < 1e-9, "{}", level.rms);
}

#[test]
fn empty_data_chunk_has_no_samples() {
    let level = of_wav(&wav(&[])).unwrap();
    assert_eq!(level.samples, 0);
    assert_eq!(level.peak, 0);
    assert_eq!(level.rms, 0.0);
}

#[test]
fn bytes_without_a_data_chunk_have_no_level() {
    assert!(of_wav(b"RIFF\0\0\0\0WAVEfmt ").is_none());
}
