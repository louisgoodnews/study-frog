//! Reading speed model: the baseline words per minute, the expected time for a text and the measured speed.

use studyfrog_core::settings::{MAX_READING_WPM, MIN_READING_WPM, ReadingTuning};

/// The assumed reading behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadingParams {
    /// Baseline silent reading speed.
    pub words_per_minute: u32,
    /// Reading in less than this percentage of the expected time counts as fast.
    pub fast_percent: u32,
    /// Reading in more than this percentage of the expected time counts as slow.
    pub slow_percent: u32,
    /// Shorter texts say too little about familiarity.
    pub min_words: usize,
}

/// The speed assumed until the user measures their own: 238 words per minute is the average silent
/// reading speed for non-fiction (Brysbaert, 2019). Fast is under 75 % of the expected time (for 20
/// words, under about 3.8 s) and slow is over 200 % (over about 10 s).
pub fn reading_params_default() -> ReadingParams {
    ReadingParams {
        words_per_minute: DEFAULT_WPM,
        fast_percent: 75,
        slow_percent: 200,
        min_words: 8,
    }
}

/// The default baseline speed.
pub const DEFAULT_WPM: u32 = 238;

/// The defaults with the user's measured speed and threshold overrides, when there are any.
pub fn reading_params(measured_wpm: Option<u32>, tuning: &ReadingTuning) -> ReadingParams {
    let d = reading_params_default();
    ReadingParams {
        words_per_minute: measured_wpm
            .map_or(DEFAULT_WPM, |w| w.clamp(MIN_READING_WPM, MAX_READING_WPM)),
        fast_percent: tuning.fast_percent.unwrap_or(d.fast_percent),
        slow_percent: tuning.slow_percent.unwrap_or(d.slow_percent),
        min_words: tuning.min_words.map_or(d.min_words, |w| w as usize),
    }
}

/// Words per minute from a timed reading, or `None` when the result is not plausible as reading
/// (nothing read, or outside the accepted speeds).
pub fn measured_wpm(words: usize, ms: u32) -> Option<u32> {
    if words == 0 || ms == 0 {
        return None;
    }
    let wpm = u32::try_from(words as u64 * 60_000 / u64::from(ms)).ok()?;
    (MIN_READING_WPM..=MAX_READING_WPM)
        .contains(&wpm)
        .then_some(wpm)
}

/// Words separated by whitespace.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// How long `words` words should take to read at the baseline speed.
pub fn expected_ms(words: usize, p: &ReadingParams) -> u32 {
    let ms = words as u64 * 60_000 / u64::from(p.words_per_minute.max(1));
    u32::try_from(ms).unwrap_or(u32::MAX)
}
