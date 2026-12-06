//! Writes 16-bit PCM mono WAV files: a 44-byte RIFF header, then the little-endian samples.
//! The output is what `stt_run` reads, and the encoder is pure so a test can check its bytes.

use std::io;
use std::path::Path;

/// Bytes in the canonical PCM WAV header written here.
const HEADER_LEN: usize = 44;

/// Encodes `samples` as a mono 16-bit PCM WAV file at `rate` samples per second.
/// The header sizes are 32-bit, so a buffer of more than 4 GiB of data is cut to that limit (never reached here).
pub fn encode_wav(samples: &[i16], rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(HEADER_LEN + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.extend(samples.iter().flat_map(|s| s.to_le_bytes()));
    out
}

/// Writes `samples` as a WAV file at `path`, replacing any file there.
/// Fails with the I/O error when the file cannot be created or written.
pub fn write_wav(path: &Path, samples: &[i16], rate: u32) -> io::Result<()> {
    std::fs::write(path, encode_wav(samples, rate))
}
