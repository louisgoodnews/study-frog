//! Playback through the headless mixer: the mixer's source is pulled by hand, so no audio device is needed.
//!
//! rodio's controls run every 5 ms of audio, and a clip starts about 256 samples (about 11 ms at 24 kHz) after it is
//! queued. The tests allow for that: they measure the tail of a pull, not the first sample.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use studyfrog_speech::Clip;
use studyfrog_speech::playback::{headless, is_idle, play, stop};

const START_LAG: usize = 512;
const STOP_LAG: usize = 240;

fn constant(value: i16, samples: usize) -> Clip {
    Clip {
        sample_rate: 24_000,
        samples: vec![value; samples],
    }
}

fn pull(source: &mut impl Iterator<Item = f32>, n: usize) -> Vec<f32> {
    (0..n).map(|_| source.next().unwrap()).collect()
}

#[test]
fn a_clip_plays_through_the_mixer() {
    let (output, mut source) = headless();
    play(&output, &constant(1000, 24_000));
    let out = pull(&mut source, START_LAG + 2000);
    assert!(
        out[START_LAG..].iter().all(|v| *v > 0.0),
        "a positive clip must come out positive after the start lag"
    );
    assert!(!is_idle(&output), "a clip in progress is not idle");
}

#[test]
fn stop_ends_the_output_within_the_control_lag_and_nothing_is_queued() {
    let (output, mut source) = headless();
    play(&output, &constant(1000, 240_000));
    let before = pull(&mut source, START_LAG + 2000);
    assert!(before[START_LAG..].iter().all(|v| *v > 0.0));

    stop(&output);
    let after = pull(&mut source, STOP_LAG + 2000);
    assert!(
        after[STOP_LAG..].iter().all(|v| *v == 0.0),
        "after the control lag no sound may come out of the stopped clip"
    );
    assert!(is_idle(&output), "nothing may stay queued after stop");
}

#[test]
fn a_new_clip_replaces_the_one_playing() {
    let (output, mut source) = headless();
    play(&output, &constant(1000, 240_000));
    let _ = pull(&mut source, START_LAG + 500);
    play(&output, &constant(-1000, 24_000));
    let next = pull(&mut source, START_LAG + 2000);
    assert!(
        next[START_LAG + STOP_LAG..].iter().all(|v| *v < 0.0),
        "the new clip replaces the old one"
    );
}

#[test]
fn an_idle_output_plays_silence() {
    let (output, mut source) = headless();
    assert!(is_idle(&output));
    assert!(pull(&mut source, 20).iter().all(|v| *v == 0.0));
}
