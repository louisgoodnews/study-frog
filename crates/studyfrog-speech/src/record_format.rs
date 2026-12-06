//! The recording format the speech-to-text adapter expects (16 kHz, mono, 16-bit PCM; STORY-0323) and the duration rule:
//! a recording shorter than 0.2 seconds is discarded.

/// Samples per second of every recording the adapter reads.
pub const TARGET_RATE: u32 = 16_000;

/// The shortest recording kept, in samples at `TARGET_RATE` (0.2 seconds).
pub const MIN_SAMPLES: usize = (TARGET_RATE / 5) as usize;

/// True when a recording of `samples` samples at `TARGET_RATE` is long enough to keep.
pub fn is_long_enough(samples: usize) -> bool {
    samples >= MIN_SAMPLES
}
