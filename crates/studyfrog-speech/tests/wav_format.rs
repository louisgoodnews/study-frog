//! Integration test of the speech crate.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use studyfrog_speech::wav::{WavError, parse};

fn header(channels: u16, bits: u16, tag: u16, data: &[u8]) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&tag.to_le_bytes());
    b.extend_from_slice(&channels.to_le_bytes());
    b.extend_from_slice(&24_000u32.to_le_bytes());
    b.extend_from_slice(&(24_000 * 2 * channels as u32).to_le_bytes());
    b.extend_from_slice(&(2 * channels).to_le_bytes());
    b.extend_from_slice(&bits.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(data.len() as u32).to_le_bytes());
    b.extend_from_slice(data);
    b
}

#[test]
fn decodes_mono_16_bit_pcm_samples() {
    let data = [1i16.to_le_bytes(), (-2i16).to_le_bytes()].concat();
    let clip = parse(&header(1, 16, 1, &data)).unwrap();
    assert_eq!(clip.sample_rate, 24_000);
    assert_eq!(clip.samples, vec![1, -2]);
}

#[test]
fn rejects_stereo_8_bit_and_float() {
    assert!(matches!(
        parse(&header(2, 16, 1, &[0; 4])),
        Err(WavError::Unsupported(_))
    ));
    assert!(matches!(
        parse(&header(1, 8, 1, &[0; 4])),
        Err(WavError::Unsupported(_))
    ));
    assert!(matches!(
        parse(&header(1, 32, 3, &[0; 4])),
        Err(WavError::Unsupported(_))
    ));
}

#[test]
fn rejects_non_riff_and_truncated_input() {
    assert_eq!(parse(b"not a wav file at all"), Err(WavError::NotRiff));
    let mut bytes = header(1, 16, 1, &[0; 8]);
    bytes.truncate(bytes.len() - 3);
    assert_eq!(parse(&bytes), Err(WavError::Truncated));
}
