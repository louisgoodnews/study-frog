//! Slaney-scaled mel filterbank, the same construction as `librosa.filters.mel(sr, n_fft, n_mels)` with
//! its default `htk=False, norm="slaney"`, which is what Whisper's own `mel_filters` were built with.
//! Returned row-major: `n_mels` rows of `n_fft / 2 + 1` weights each.

/// The linear slope of the mel scale below the break frequency, in Hz per mel.
const F_SP: f64 = 200.0 / 3.0;
/// The frequency in Hz where the mel scale changes from linear to logarithmic.
const MIN_LOG_HZ: f64 = 1000.0;

/// The step of the logarithmic part of the mel scale per mel.
fn logstep() -> f64 {
    (6.4f64).ln() / 27.0
}

/// Converts a frequency in Hz to the mel scale.
fn hz_to_mel(hz: f64) -> f64 {
    let min_log_mel = MIN_LOG_HZ / F_SP;
    if hz >= MIN_LOG_HZ {
        min_log_mel + (hz / MIN_LOG_HZ).ln() / logstep()
    } else {
        hz / F_SP
    }
}

/// Converts a mel value back to a frequency in Hz.
fn mel_to_hz(mel: f64) -> f64 {
    let min_log_mel = MIN_LOG_HZ / F_SP;
    if mel >= min_log_mel {
        MIN_LOG_HZ * (logstep() * (mel - min_log_mel)).exp()
    } else {
        mel * F_SP
    }
}

/// Builds the mel filter bank as a flat array of weights, one row per mel band.
pub fn mel_filters(n_mels: usize, n_fft: usize, sample_rate: f64) -> Vec<f32> {
    let bins = n_fft / 2 + 1;
    let (lo, hi) = (hz_to_mel(0.0), hz_to_mel(sample_rate / 2.0));
    // n_mels + 2 edge points, evenly spaced on the mel scale.
    let edges: Vec<f64> = (0..n_mels + 2)
        .map(|i| mel_to_hz(lo + (hi - lo) * i as f64 / (n_mels + 1) as f64))
        .collect();
    let fft_hz: Vec<f64> = (0..bins).map(|k| k as f64 * sample_rate / n_fft as f64).collect();
    let mut out = vec![0f32; n_mels * bins];
    for m in 0..n_mels {
        let (left, centre, right) = (edges[m], edges[m + 1], edges[m + 2]);
        let norm = 2.0 / (right - left);
        for (k, &f) in fft_hz.iter().enumerate() {
            let rising = (f - left) / (centre - left);
            let falling = (right - f) / (right - centre);
            let w = rising.min(falling).max(0.0);
            out[m * bins + k] = (w * norm) as f32;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_and_nonnegative() {
        let f = mel_filters(80, 400, 16000.0);
        assert_eq!(f.len(), 80 * 201);
        assert!(f.iter().all(|&w| w >= 0.0));
        // Every mel band has some support.
        for m in 0..80 {
            assert!(f[m * 201..(m + 1) * 201].iter().any(|&w| w > 0.0), "band {m} empty");
        }
    }
}
