//! Reads the 16-bit PCM mono WAV that `sherpa-onnx-offline-tts` writes (24 000 Hz for Kokoro).
//! Only the format the runtime produces is accepted; anything else is an error, not a guess.

use std::fmt;

/// Decoded mono samples and their sample rate.
#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    /// Samples per second.
    pub sample_rate: u32,
    /// Mono samples, signed 16-bit.
    pub samples: Vec<i16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Why a WAV could not be read.
pub enum WavError {
    /// The bytes are not a RIFF/WAVE file.
    NotRiff,
    /// A required chunk is absent.
    MissingChunk(&'static str),
    /// The format is not 16-bit PCM mono.
    Unsupported(String),
    /// A chunk runs past the end of the data.
    Truncated,
}

impl fmt::Display for WavError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WavError::NotRiff => write!(f, "not a RIFF/WAVE file"),
            WavError::MissingChunk(name) => write!(f, "missing '{name}' chunk"),
            WavError::Unsupported(what) => write!(f, "unsupported WAV format: {what}"),
            WavError::Truncated => write!(f, "truncated WAV data"),
        }
    }
}

/// Reads a little-endian u16 at the given byte offset, or None when the bytes are not there.
fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

/// Reads a little-endian u32 at the given byte offset, or None when the bytes are not there.
fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// Parses a RIFF/WAVE byte buffer holding PCM, one channel, 16 bits per sample.
pub fn parse(bytes: &[u8]) -> Result<Clip, WavError> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(WavError::NotRiff);
    }
    let mut at = 12;
    let mut format: Option<(u16, u16, u32, u16)> = None;
    let mut data: Option<&[u8]> = None;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let size = u32_at(bytes, at + 4).ok_or(WavError::Truncated)? as usize;
        let body_start = at + 8;
        let body_end = body_start.checked_add(size).ok_or(WavError::Truncated)?;
        if body_end > bytes.len() {
            return Err(WavError::Truncated);
        }
        match id {
            b"fmt " => {
                let tag = u16_at(bytes, body_start).ok_or(WavError::Truncated)?;
                let channels = u16_at(bytes, body_start + 2).ok_or(WavError::Truncated)?;
                let rate = u32_at(bytes, body_start + 4).ok_or(WavError::Truncated)?;
                let bits = u16_at(bytes, body_start + 14).ok_or(WavError::Truncated)?;
                format = Some((tag, channels, rate, bits));
            }
            b"data" => data = Some(&bytes[body_start..body_end]),
            _ => {}
        }
        // Chunks are word-aligned: an odd size has one pad byte.
        at = body_end + (size & 1);
    }
    let (tag, channels, rate, bits) = format.ok_or(WavError::MissingChunk("fmt "))?;
    let data = data.ok_or(WavError::MissingChunk("data"))?;
    if tag != 1 || channels != 1 || bits != 16 {
        return Err(WavError::Unsupported(format!(
            "tag {tag}, {channels} channel(s), {bits} bit"
        )));
    }
    let samples = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| i16::from_le_bytes(*pair))
        .collect();
    Ok(Clip {
        sample_rate: rate,
        samples,
    })
}
