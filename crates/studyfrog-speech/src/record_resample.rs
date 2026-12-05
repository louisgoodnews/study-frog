//! Converts captured mono samples to the adapter's format: 16 kHz, 16-bit PCM.
//! Downsampling averages each run of input samples, which also low-pass filters the speech band. Upsampling
//! (an input rate below 16 kHz, rare for microphones) interpolates linearly. No dependency is used for this.

use crate::record_format::TARGET_RATE;

/// Resamples `mono` from `rate` samples per second to `TARGET_RATE`. An empty input gives an empty output.
pub fn to_target_rate(mono: &[f32], rate: u32) -> Vec<f32> {
    if mono.is_empty() || rate == 0 {
        return Vec::new();
    }
    if rate == TARGET_RATE {
        return mono.to_vec();
    }
    if rate > TARGET_RATE {
        average_down(mono, rate)
    } else {
        interpolate_up(mono, rate)
    }
}

/// Converts samples in `-1.0..=1.0` to signed 16-bit PCM, clamping values outside that range.
pub fn to_pcm16(samples: &[f32]) -> Vec<i16> {
    samples
        .iter()
        .map(|s| (s.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16)
        .collect()
}

/// Each output sample is the mean of the input samples that fall in its interval.
fn average_down(mono: &[f32], rate: u32) -> Vec<f32> {
    let (from, to) = (u64::from(rate), u64::from(TARGET_RATE));
    let out_len = (mono.len() as u64 * to / from) as usize;
    (0..out_len)
        .map(|i| {
            let i = i as u64;
            let start = ((i * from / to) as usize).min(mono.len() - 1);
            let end = ((((i + 1) * from / to) as usize).min(mono.len())).max(start + 1);
            let window = &mono[start..end];
            window.iter().sum::<f32>() / window.len() as f32
        })
        .collect()
}

/// Each output sample is a linear interpolation between the two input samples around its position.
fn interpolate_up(mono: &[f32], rate: u32) -> Vec<f32> {
    let ratio = f64::from(rate) / f64::from(TARGET_RATE);
    let out_len = (mono.len() as f64 / ratio) as usize;
    let last = mono.len() - 1;
    (0..out_len)
        .map(|i| {
            let pos = i as f64 * ratio;
            let idx = (pos as usize).min(last);
            let frac = (pos - idx as f64) as f32;
            let next = mono[(idx + 1).min(last)];
            mono[idx] + (next - mono[idx]) * frac
        })
        .collect()
}
